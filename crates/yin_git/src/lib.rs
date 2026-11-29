//! Git model for yin. No UI dependencies.
//!
//! Every operation shells out to the `git` CLI so hooks, signing, credential
//! helpers and config behave exactly as they do in a terminal.

mod compare;
mod generated;
mod github;
mod history;
mod patch;
mod status;

use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context as _, Result, anyhow, bail};

pub use compare::{Layer, Stack};
pub use generated::looks_generated;
pub use github::{PullRequest, ReviewComment, ReviewThread};
pub use history::{BlameLine, BranchRef, Commit, Stash, Worktree};
pub use patch::{FilePatch, LinePosition, RowKind, Side};
pub use status::{Branch, Change, FileStatus, Status, StatusEntry};

/// What [`Repository::stage_from_head`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartialStage {
    Staged,
    Unstaged,
}

/// A git working tree, addressed by its top-level directory.
#[derive(Clone, Debug)]
pub struct Repository {
    workdir: PathBuf,
}

/// An operation git stopped in the middle of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InProgress {
    Merge,
    Rebase,
}

/// Joins two multi-file patches, ordering files by path as git would.
fn merge_by_path(a: &str, b: &str) -> String {
    if b.is_empty() {
        return a.to_owned();
    }
    if a.is_empty() {
        return b.to_owned();
    }
    let mut files: Vec<&str> = file_sections(a).chain(file_sections(b)).collect();
    files.sort_by_key(|file| {
        file.lines()
            .next()
            .and_then(|line| line.rsplit_once(" b/"))
            .map(|(_, path)| path)
    });
    files.concat()
}

/// Each file's part of a patch, from its `diff --git` line.
fn file_sections(patch: &str) -> impl Iterator<Item = &str> {
    let mut starts: Vec<usize> = patch
        .match_indices("diff --git ")
        .map(|(ix, _)| ix)
        .filter(|ix| *ix == 0 || patch.as_bytes()[ix - 1] == b'\n')
        .collect();
    starts.push(patch.len());
    (0..starts.len() - 1).map(move |ix| &patch[starts[ix]..starts[ix + 1]])
}

/// Whether a failed pull means the branches diverged.
pub fn is_diverged_error(error: &str) -> bool {
    let error = error.to_lowercase();
    error.contains("not possible to fast-forward") || error.contains("diverg")
}

/// Whether a failed push was rejected because the remote moved.
pub fn is_rejected_push(error: &str) -> bool {
    let error = error.to_lowercase();
    error.contains("rejected")
        && (error.contains("non-fast-forward") || error.contains("fetch first"))
}

/// Which side of the index a diff compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiffTarget {
    /// HEAD against the index (`git diff --cached`).
    Staged,
    /// The index against the working tree (`git diff`).
    Unstaged,
    /// An untracked file, shown as fully added.
    Untracked,
}

const DIFF_ARGS: &[&str] = &[
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--find-renames",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// Patches for reading carry whole files, so the diff view can reveal any
/// unchanged line; it folds them away until asked. Patches for staging keep
/// git's usual three lines.
const WHOLE_FILES: &str = "--unified=1000000";

impl Repository {
    /// Opens the repository that contains `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let output = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .context("couldn't run git; is it installed?")?;
        if !output.status.success() {
            bail!("{} is not inside a git repository", path.display());
        }
        let top = String::from_utf8(output.stdout)?.trim_end().to_owned();
        Ok(Self {
            workdir: PathBuf::from(top),
        })
    }

    pub fn workdir(&self) -> &Path {
        &self.workdir
    }

    /// The directory name, for titles.
    pub fn name(&self) -> String {
        self.workdir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.workdir.display().to_string())
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        command
            .arg("--no-pager")
            .arg("-C")
            .arg(&self.workdir)
            .args(["-c", "core.quotepath=false"])
            // Reads must never take index.lock: agents run git in the same tree.
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null());
        command
    }

    /// Runs git with `args` and returns stdout. Fails with git's stderr.
    pub fn git<I, S>(&self, args: I) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run(args, None, &[0])
    }

    fn run<I, S>(&self, args: I, stdin: Option<&str>, ok_codes: &[i32]) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = self.command();
        command
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if stdin.is_some() {
            command.stdin(Stdio::piped());
        }
        let mut child = command.spawn().context("couldn't run git")?;
        if let Some(input) = stdin {
            child
                .stdin
                .take()
                .expect("stdin is piped")
                .write_all(input.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        let code = output.status.code().unwrap_or(-1);
        if !ok_codes.contains(&code) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let message = if stderr.trim().is_empty() {
                stdout
            } else {
                stderr
            };
            return Err(anyhow!("{}", message.trim()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn status(&self) -> Result<Status> {
        let output = self.git([
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=all",
        ])?;
        status::parse(&output)
    }

    /// A unified patch for `path` on one side of the index.
    pub fn diff(&self, path: &str, target: DiffTarget) -> Result<String> {
        match target {
            DiffTarget::Staged => self.git(
                ["diff", "--cached"]
                    .iter()
                    .chain(DIFF_ARGS)
                    .chain(&["--", path]),
            ),
            DiffTarget::Unstaged => self.git(["diff"].iter().chain(DIFF_ARGS).chain(&["--", path])),
            // `--no-index` exits 1 when the files differ, which is always.
            DiffTarget::Untracked => self.run(
                ["diff", "--no-index"]
                    .iter()
                    .chain(DIFF_ARGS)
                    .chain(&["--", "/dev/null", path]),
                None,
                &[0, 1],
            ),
        }
    }

    /// One patch with every change against HEAD: staged, unstaged and
    /// untracked, skipping `hidden` paths. Files in `whole` carry their whole
    /// text so unchanged lines can be revealed; the rest keep git's three
    /// lines of context. Before the first commit, against the empty tree.
    pub fn diff_all(
        &self,
        status: &Status,
        hidden: &dyn Fn(&str) -> bool,
        whole: &dyn Fn(&str) -> bool,
    ) -> Result<String> {
        let (whole_files, tracked): (Vec<&str>, Vec<&str>) = status
            .entries
            .iter()
            .filter(|entry| entry.status != FileStatus::Untracked && !hidden(&entry.path))
            .map(|entry| entry.path.as_str())
            .partition(|path| whole(path));
        let base = self.head_or_empty_tree();
        let diff = |paths: &[&str], context: Option<&str>| -> Result<String> {
            if paths.is_empty() {
                return Ok(String::new());
            }
            self.git(
                ["diff", base]
                    .into_iter()
                    .chain(context)
                    .chain(DIFF_ARGS.iter().copied())
                    .chain(["--"])
                    .chain(paths.iter().copied()),
            )
        };
        // Two runs, merged back into git's path order.
        let mut patch = merge_by_path(
            &diff(&tracked, None)?,
            &diff(&whole_files, Some(WHOLE_FILES))?,
        );
        for entry in status.untracked() {
            if hidden(&entry.path) {
                continue;
            }
            patch.push_str(&self.diff(&entry.path, DiffTarget::Untracked)?);
        }
        Ok(patch)
    }

    /// Stages the changes picked from `path`'s diff against HEAD: the rows from
    /// `start` to `end`, or with `whole_hunk` the hunk `start` is in. When all
    /// of them are staged already, unstages them instead.
    pub fn stage_from_head(
        &self,
        path: &str,
        start: LinePosition,
        end: LinePosition,
        whole_hunk: bool,
    ) -> Result<PartialStage> {
        let head = self.git(
            ["diff", self.head_or_empty_tree()]
                .iter()
                .chain(DIFF_ARGS)
                .chain(&["--", path]),
        )?;
        let head = FilePatch::parse(&head)?;
        let picked = if whole_hunk {
            head.hunk_rows(start)
        } else {
            head.rows_between(start, end)
        };
        // The picked changes, by HEAD line (deletions) and working tree line
        // (additions); both sides are the same in every diff below.
        let mut removed = std::collections::HashSet::new();
        let mut added = std::collections::HashSet::new();
        for (ix, row) in head.rows().enumerate() {
            if !picked.contains(&ix) {
                continue;
            }
            match row.kind {
                RowKind::Deletion => removed.extend(row.old_line),
                RowKind::Addition => added.extend(row.new_line),
                RowKind::Context => {}
            }
        }
        if removed.is_empty() && added.is_empty() {
            bail!("the selection contains no changes");
        }
        let staged = FilePatch::parse(&self.diff(path, DiffTarget::Staged)?)?;
        let unstaged = FilePatch::parse(&self.diff(path, DiffTarget::Unstaged)?)?;
        // Unstaged rows: additions are working tree lines, deletions index
        // lines, which the staged diff maps back to HEAD.
        let to_stage: Vec<usize> = unstaged
            .rows()
            .enumerate()
            .filter(|(_, row)| match row.kind {
                RowKind::Addition => row.new_line.is_some_and(|line| added.contains(&line)),
                RowKind::Deletion => row
                    .old_line
                    .and_then(|line| staged.map_line(Side::New, line))
                    .is_some_and(|line| removed.contains(&line)),
                RowKind::Context => false,
            })
            .map(|(ix, _)| ix)
            .collect();
        if !to_stage.is_empty() {
            self.apply_to_index(&unstaged.select(&to_stage, false)?, false)?;
            return Ok(PartialStage::Staged);
        }
        // Staged rows: deletions are HEAD lines, additions index lines, which
        // the unstaged diff maps on to the working tree.
        let to_unstage: Vec<usize> = staged
            .rows()
            .enumerate()
            .filter(|(_, row)| match row.kind {
                RowKind::Deletion => row.old_line.is_some_and(|line| removed.contains(&line)),
                RowKind::Addition => row
                    .new_line
                    .and_then(|line| unstaged.map_line(Side::Old, line))
                    .is_some_and(|line| added.contains(&line)),
                RowKind::Context => false,
            })
            .map(|(ix, _)| ix)
            .collect();
        if to_unstage.is_empty() {
            bail!("the selection contains no changes");
        }
        self.apply_to_index(&staged.select(&to_unstage, true)?, true)?;
        Ok(PartialStage::Unstaged)
    }

    /// HEAD, or the empty tree before the first commit, so diffing against
    /// it shows everything as added.
    fn head_or_empty_tree(&self) -> &'static str {
        if self.has_head() {
            "HEAD"
        } else {
            compare::EMPTY_TREE
        }
    }

    /// Stages `paths`, including deletions.
    pub fn stage(&self, paths: &[&str]) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        self.git(["add", "-A", "--"].iter().chain(paths)).map(drop)
    }

    /// Stages everything in the working tree.
    pub fn stage_all(&self) -> Result<()> {
        self.git(["add", "-A"]).map(drop)
    }

    /// Removes `paths` from the index, keeping working tree changes.
    pub fn unstage(&self, paths: &[&str]) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        if self.has_head() {
            self.git(["restore", "--staged", "--"].iter().chain(paths))
                .map(drop)
        } else {
            // No commit to restore from yet.
            self.git(
                ["rm", "--cached", "-r", "--quiet", "--"]
                    .iter()
                    .chain(paths),
            )
            .map(drop)
        }
    }

    pub fn unstage_all(&self) -> Result<()> {
        if self.has_head() {
            self.git(["reset", "--quiet"]).map(drop)
        } else {
            self.git(["rm", "--cached", "-r", "--quiet", "."]).map(drop)
        }
    }

    /// Throws away unstaged changes to tracked `paths`. Destructive.
    pub fn discard(&self, paths: &[&str]) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        self.git(["restore", "--worktree", "--"].iter().chain(paths))
            .map(drop)
    }

    /// Deletes untracked `paths` from disk. Destructive.
    pub fn remove_untracked(&self, paths: &[&str]) -> Result<()> {
        for path in paths {
            let full = self.workdir.join(path);
            std::fs::remove_file(&full)
                .with_context(|| format!("couldn't remove {}", full.display()))?;
        }
        Ok(())
    }

    /// Commits the index with `message`. Hooks run; their output is the error.
    pub fn commit(&self, message: &str, amend: bool) -> Result<()> {
        let mut args = vec!["commit", "--file=-", "--cleanup=strip"];
        if amend {
            args.push("--amend");
        }
        self.run(args, Some(message), &[0]).map(drop)
    }

    /// The full message of HEAD, for prefilling an amend.
    pub fn head_message(&self) -> Result<String> {
        Ok(self
            .git(["log", "-1", "--format=%B"])?
            .trim_end()
            .to_owned())
    }

    /// This worktree's git dir and the common dir shared by all worktrees.
    /// They differ for linked worktrees, and both can live outside `workdir`.
    pub fn git_dirs(&self) -> Result<(PathBuf, PathBuf)> {
        let output = self.git(["rev-parse", "--absolute-git-dir", "--git-common-dir"])?;
        let mut lines = output.lines();
        let (Some(git_dir), Some(common_dir)) = (lines.next(), lines.next()) else {
            bail!("unexpected rev-parse output: {output}");
        };
        let git_dir = PathBuf::from(git_dir);
        // `--git-common-dir` is relative to the working directory when inside it.
        let common_dir = self.workdir.join(common_dir);
        Ok((git_dir, common_dir.canonicalize().unwrap_or(common_dir)))
    }

    /// Applies a partial patch from [`FilePatch::select`] to the index:
    /// staging it, or with `reverse`, unstaging it.
    pub fn apply_to_index(&self, patch: &str, reverse: bool) -> Result<()> {
        let mut args = vec!["apply", "--cached", "--recount", "--whitespace=nowarn"];
        if reverse {
            args.push("--reverse");
        }
        args.push("-");
        self.run(args, Some(patch), &[0]).map(drop)
    }

    /// Commits reachable from HEAD, newest first.
    pub fn log(&self, limit: usize) -> Result<Vec<Commit>> {
        if !self.has_head() {
            return Ok(Vec::new());
        }
        let output = self.git([
            "log",
            "-z",
            "--no-show-signature",
            "--encoding=UTF-8",
            history::LOG_FORMAT,
            &format!("--max-count={limit}"),
            "HEAD",
            "--",
        ])?;
        history::parse_log(&output)
    }

    /// Commits that changed `path`, newest first, following renames.
    pub fn file_log(&self, path: &str, limit: usize) -> Result<Vec<Commit>> {
        if !self.has_head() {
            return Ok(Vec::new());
        }
        let output = self.git([
            "log",
            "-z",
            "--follow",
            "--no-show-signature",
            "--encoding=UTF-8",
            history::LOG_FORMAT,
            &format!("--max-count={limit}"),
            "HEAD",
            "--",
            path,
        ])?;
        history::parse_log(&output)
    }

    /// The working file's lines, each with the commit that last changed it.
    pub fn blame(&self, path: &str) -> Result<Vec<BlameLine>> {
        let output = self.git(["blame", "--porcelain", "--", path])?;
        Ok(history::parse_blame(&output))
    }

    /// Blame for `contents` as the text of `path`, such as an editor's
    /// unsaved buffer: lines that differ from HEAD aren't committed yet.
    pub fn blame_contents(&self, path: &str, contents: &str) -> Result<Vec<BlameLine>> {
        let output = self.run(
            ["blame", "--porcelain", "--contents", "-", "--", path],
            Some(contents),
            &[0],
        )?;
        Ok(history::parse_blame(&output))
    }

    /// What a commit changed in one file, following a rename.
    pub fn commit_file_patch(&self, oid: &str, path: &str) -> Result<String> {
        self.git(
            [
                "show",
                "--format=",
                "--first-parent",
                "--no-show-signature",
                WHOLE_FILES,
            ]
            .iter()
            .chain(DIFF_ARGS)
            .chain(&[oid, "--", path]),
        )
    }

    /// A commit's full message.
    pub fn commit_message(&self, oid: &str) -> Result<String> {
        Ok(self
            .git([
                "show",
                "--no-patch",
                "--no-show-signature",
                "--format=%B",
                oid,
                "--",
            ])?
            .trim_end()
            .to_owned())
    }

    /// The patch a commit introduces; merges against their first parent.
    pub fn commit_patch(&self, oid: &str) -> Result<String> {
        self.git(
            [
                "show",
                "--format=",
                "--first-parent",
                "--no-show-signature",
                WHOLE_FILES,
            ]
            .iter()
            .chain(DIFF_ARGS)
            .chain(&[oid, "--"]),
        )
    }

    pub fn branches(&self) -> Result<Vec<BranchRef>> {
        let output = self.git([
            "for-each-ref",
            history::BRANCH_FORMAT,
            "refs/heads",
            "refs/remotes",
        ])?;
        history::parse_branches(&output)
    }

    /// Checks out a branch. A remote branch gets a local tracking branch.
    pub fn switch(&self, branch: &BranchRef) -> Result<()> {
        if branch.is_remote {
            self.git(["switch", "--track", &branch.name]).map(drop)
        } else {
            self.git(["switch", &branch.name]).map(drop)
        }
    }

    /// Creates a branch at HEAD and checks it out.
    pub fn create_branch(&self, name: &str) -> Result<()> {
        self.git(["check-ref-format", "--branch", name])
            .map_err(|_| anyhow!("{name:?} is not a valid branch name"))?;
        self.git(["switch", "--create", name]).map(drop)
    }

    /// The web page of the repository `origin` (else the first remote)
    /// points at, such as `https://github.com/owner/repo`, when its host
    /// serves one.
    pub fn web_url(&self) -> Option<String> {
        let remotes = self.remotes().ok()?;
        let remote = remotes
            .iter()
            .find(|name| *name == "origin")
            .or(remotes.first())?;
        let url = self.git(["remote", "get-url", remote]).ok()?;
        web_url_of(url.trim())
    }

    pub fn remotes(&self) -> Result<Vec<String>> {
        Ok(self.git(["remote"])?.lines().map(str::to_owned).collect())
    }

    pub fn fetch(&self) -> Result<()> {
        self.git(["fetch", "--all", "--prune"]).map(drop)
    }

    /// Fast-forwards to the upstream; refuses to create a merge.
    pub fn pull(&self) -> Result<()> {
        self.git(["pull", "--ff-only"]).map(drop)
    }

    /// Pushes the current branch, setting its upstream on the first push.
    pub fn push(&self, branch: &Branch) -> Result<()> {
        if branch.upstream.is_some() {
            return self.git(["push"]).map(drop);
        }
        if branch.head.is_none() {
            bail!("HEAD is detached; switch to a branch to push");
        }
        let remotes = self.remotes()?;
        let remote = remotes
            .iter()
            .find(|remote| *remote == "origin")
            .or(remotes.first())
            .ok_or_else(|| anyhow!("this repository has no remote to push to"))?;
        self.git(["push", "--set-upstream", remote, "HEAD"])
            .map(drop)
    }

    pub fn stashes(&self) -> Result<Vec<Stash>> {
        Ok(history::parse_stashes(&self.git([
            "stash",
            "list",
            "--format=%s",
        ])?))
    }

    /// Stashes all changes, untracked files included.
    pub fn stash_push(&self, message: Option<&str>) -> Result<()> {
        let mut args = vec!["stash", "push", "--include-untracked"];
        if let Some(message) = message {
            args.extend(["--message", message]);
        }
        self.git(args).map(drop)
    }

    pub fn stash_pop(&self, stash: &Stash) -> Result<()> {
        self.git(["stash", "pop", "--index", &stash.reference()])
            .map(drop)
    }

    pub fn stash_drop(&self, stash: &Stash) -> Result<()> {
        self.git(["stash", "drop", &stash.reference()]).map(drop)
    }

    pub fn stash_patch(&self, stash: &Stash) -> Result<String> {
        self.git(
            [
                "stash",
                "show",
                "--patch",
                "--include-untracked",
                WHOLE_FILES,
            ]
            .iter()
            .chain(DIFF_ARGS)
            .chain(&[stash.reference().as_str()]),
        )
    }

    /// Marks a conflicted file resolved with `contents`.
    pub fn resolve_conflict(&self, path: &str, contents: &str) -> Result<()> {
        std::fs::write(self.workdir.join(path), contents)
            .with_context(|| format!("couldn't write {path}"))?;
        self.stage(&[path])
    }

    /// The working file of a conflicted path, markers included.
    pub fn read_file(&self, path: &str) -> Result<String> {
        std::fs::read_to_string(self.workdir.join(path))
            .with_context(|| format!("couldn't read {path}"))
    }

    /// Whether a merge is waiting for its conflicts to be resolved.
    pub fn merge_in_progress(&self) -> Result<bool> {
        Ok(self.in_progress()? == Some(InProgress::Merge))
    }

    /// A merge or rebase that stopped part way, waiting for the user.
    pub fn in_progress(&self) -> Result<Option<InProgress>> {
        let (git_dir, _) = self.git_dirs()?;
        Ok(
            if git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists() {
                Some(InProgress::Rebase)
            } else if git_dir.join("MERGE_HEAD").exists() {
                Some(InProgress::Merge)
            } else {
                None
            },
        )
    }

    /// The message git prepared for the merge commit, without comment lines.
    pub fn merge_message(&self) -> Result<Option<String>> {
        let (git_dir, _) = self.git_dirs()?;
        let Ok(text) = std::fs::read_to_string(git_dir.join("MERGE_MSG")) else {
            return Ok(None);
        };
        let message: Vec<&str> = text.lines().filter(|line| !line.starts_with('#')).collect();
        let message = message.join("\n").trim().to_owned();
        Ok((!message.is_empty()).then_some(message))
    }

    /// Rebases local commits onto the upstream, for a diverged branch.
    pub fn pull_rebase(&self) -> Result<()> {
        self.git(["pull", "--rebase"]).map(drop)
    }

    /// Pushes over a remote branch that moved, unless it moved again since
    /// the last fetch.
    pub fn push_force_with_lease(&self) -> Result<()> {
        self.git(["push", "--force-with-lease"]).map(drop)
    }

    pub fn abort_rebase(&self) -> Result<()> {
        self.git(["rebase", "--abort"]).map(drop)
    }

    /// Continues a rebase after conflicts are resolved and staged, keeping
    /// each commit's message.
    pub fn continue_rebase(&self) -> Result<()> {
        self.git(["-c", "core.editor=true", "rebase", "--continue"])
            .map(drop)
    }

    pub fn abort_merge(&self) -> Result<()> {
        self.git(["merge", "--abort"]).map(drop)
    }

    /// Every worktree of this repository, the main one first.
    pub fn worktrees(&self) -> Result<Vec<Worktree>> {
        Ok(history::parse_worktrees(&self.git([
            "worktree",
            "list",
            "--porcelain",
            "-z",
        ])?))
    }

    pub fn has_head(&self) -> bool {
        self.git(["rev-parse", "--verify", "--quiet", "HEAD"])
            .is_ok()
    }
}

#[cfg(test)]
mod tests;

/// The https page for a remote URL: `git@host:owner/repo.git`,
/// `ssh://git@host/owner/repo`, or `https://host/owner/repo.git`.
pub fn web_url_of(remote: &str) -> Option<String> {
    let rest = remote.trim().trim_end_matches('/');
    let (host, path) = if let Some(rest) = rest
        .strip_prefix("https://")
        .or_else(|| rest.strip_prefix("http://"))
        .or_else(|| rest.strip_prefix("ssh://"))
        .or_else(|| rest.strip_prefix("git://"))
    {
        rest.split_once('/')?
    } else {
        // scp-like: user@host:path
        let (host, path) = rest.split_once(':')?;
        if host.contains('/') {
            return None;
        }
        (host, path)
    };
    // Drop credentials and ports.
    let host = host.rsplit('@').next()?;
    let host = host.split(':').next()?;
    let path = path.trim_start_matches('/').trim_end_matches(".git");
    if host.is_empty() || path.split('/').filter(|part| !part.is_empty()).count() < 2 {
        return None;
    }
    Some(format!("https://{host}/{path}"))
}

/// A commit's page under a repository's web URL.
pub fn commit_web_url(web_url: &str, oid: &str) -> String {
    format!("{web_url}/commit/{oid}")
}

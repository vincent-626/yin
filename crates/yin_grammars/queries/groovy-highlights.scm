; Groovy (and Jenkinsfile) highlights for amaanq/tree-sitter-groovy, written
; for yin. The grammar extends tree-sitter-java, so these follow its node names.

(line_comment) @comment
(block_comment) @comment
(shebang) @comment

[
  (string_literal)
  (multiline_string_fragment)
  (character_literal)
] @string
(escape_sequence) @string.escape

[
  (decimal_integer_literal)
  (hex_integer_literal)
  (octal_integer_literal)
  (binary_integer_literal)
  (decimal_floating_point_literal)
  (hex_floating_point_literal)
] @number

[(true) (false)] @boolean
(null_literal) @constant.builtin
[(this) (super)] @variable.special

(type_identifier) @type
[(integral_type) (floating_point_type) (boolean_type) (void_type)] @type

(annotation name: (identifier) @attribute)
(marker_annotation name: (identifier) @attribute)

(method_invocation name: (identifier) @function)
(juxt_function_call name: (identifier) @function)
(function_definition name: (identifier) @function)
(method_declaration name: (identifier) @function)

(map_item key: (identifier) @property)

[
  "abstract" "as" "assert" "break" "case" "catch" "class" "continue" "def"
  "default" "do" "else" "enum" "extends" "final" "finally" "for" "if"
  "implements" "import" "in" "instanceof" "interface" "new" "package"
  "private" "protected" "public" "return" "static" "switch" "synchronized"
  "throw" "throws" "try" "while"
] @keyword

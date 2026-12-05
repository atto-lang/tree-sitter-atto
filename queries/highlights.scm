(line_comment) @comment
(integer_literal) @number
(function_declaration name: (identifier) @function)
(call_expression function: (identifier) @function.call)
(parameter name: (identifier) @variable.parameter)
(type_reference (identifier) @type)
["pub" "fnc" "return" "val" "if" "then" "else" "fi" "infer"] @keyword
["+" "-" "*" "eq" "neq" "<" ">" "<=" ">=" "="] @operator

// Bounded scalar tooling profile; not the normative Atto grammar.
module.exports = grammar({
  name: 'atto',
  extras: $ => [/\s/, $.line_comment],
  word: $ => $.identifier,
  rules: {
    source_file: $ => repeat($.function_declaration),
    function_declaration: $ => seq(
      optional('pub'), 'fnc', field('name', $.identifier),
      field('parameters', $.parameter_list),
      choice(':', '->'), field('result', $.result_type),
      field('body', $.block)
    ),
    parameter_list: $ => seq('(', optional(seq($.parameter, repeat(seq(',', $.parameter)))), ')'),
    parameter: $ => seq(field('type', $.type_reference), field('name', $.identifier)),
    type_reference: $ => $.identifier,
    result_type: $ => choice($.type_reference, 'infer'),
    block: $ => seq('{', repeat($._statement), '}'),
    _statement: $ => choice($.return_statement, $.value_declaration, $.if_statement, $.expression_statement),
    return_statement: $ => seq('return', optional($._expression), ';'),
    value_declaration: $ => seq('val', field('name', $.identifier), ':',
      field('type', $.type_reference), '=', field('value', $._expression), ';'),
    if_statement: $ => seq('if', field('condition', $._expression), 'then',
      repeat($._statement), optional(seq('else', repeat($._statement))), 'fi'),
    expression_statement: $ => seq($._expression, ';'),
    _expression: $ => choice($.identifier, $.integer_literal, $.parenthesized_expression,
      $.call_expression, $.unary_expression, $.binary_expression),
    parenthesized_expression: $ => seq('(', $._expression, ')'),
    call_expression: $ => prec(6, seq(field('function', $.identifier),
      field('arguments', $.argument_list))),
    argument_list: $ => seq('(', optional(seq($._expression, repeat(seq(',', $._expression)))), ')'),
    unary_expression: $ => prec(5, seq(field('operator', '-'), field('operand', $._expression))),
    binary_expression: $ => choice(
      ...[['eq', 1], ['neq', 1], ['<', 2], ['>', 2], ['<=', 2], ['>=', 2],
          ['+', 3], ['-', 3], ['*', 4]].map(([op, precedence]) =>
        prec.left(precedence, seq(field('left', $._expression),
          field('operator', op), field('right', $._expression))))
    ),
    integer_literal: _ => /[0-9]+/,
    identifier: _ => /[A-Za-z_][A-Za-z_0-9]*/,
    line_comment: _ => token(seq('//', /[^\r\n]*/)),
  },
});

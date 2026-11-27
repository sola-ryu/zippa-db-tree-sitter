export default {

  pragma_statement: $ => seq(
    $.keyword_pragma,
    field('name', $.object_reference),
    optional(choice(
      // ON is a real keyword token (JOIN ... ON), so it cannot parse as an
      // expression value; accept it explicitly. OFF has no keyword token and
      // already parses as an identifier expression, so it needs no case here.
      // Upstream: RelativelyUnknown/tree-sitter-sql-polyglot#30, PR #31.
      seq('=', field('value', choice($._expression, $.keyword_on))),
      seq('(', field('value', choice($._expression, $.keyword_on)), ')'),
    )),
  ),

};

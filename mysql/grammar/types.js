import { make_keyword, wrapped_in_parenthesis } from '../../grammar/helpers.js';

// MySQL numeric-type signedness (UNSIGNED / SIGNED / ZEROFILL) and the
// TINYINT / MEDIUMINT integer types, which the ANSI base grammar does not
// have. The base _type is overridden below to include the two new types;
// the other numeric types are redefined here as their base form plus an
// optional signedness suffix. MariaDB inherits all of this from MySQL.

// parametric_type is copied from grammar/types.js (it is module-local
// there, not exported): a type keyword, optionally followed by a parenthesised
// size / precision list whose values are literals.
function parametric_type($, type, params = ['size']) {
  return prec.right(1,
    choice(
      type,
      seq(
        type,
        wrapped_in_parenthesis(
          seq(
            field(params.shift(), alias($._natural_number, $.literal)),
            ...params.map(p => seq(',', field(p, alias($._natural_number, $.literal)))),
          ),
        ),
      ),
    ),
  )
}

export default {

  // Signedness suffix for MySQL numeric types. At least one keyword must
  // be present (no empty match): INT UNSIGNED, INT SIGNED, INT ZEROFILL
  // (ZEROFILL implies UNSIGNED), INT UNSIGNED ZEROFILL, DECIMAL(10,2) UNSIGNED.
  _mysql_signedness: $ => choice(
    $.keyword_unsigned,
    $.keyword_signed,
    $.keyword_zerofill,
    seq($.keyword_unsigned, $.keyword_zerofill),
    seq($.keyword_signed, $.keyword_zerofill),
  ),

  // TINYINT / MEDIUMINT are not in the base grammar; they parse as a
  // custom type (object_reference) without these rules.
  tinyint: $ => seq(parametric_type($, $.keyword_tinyint), optional($._mysql_signedness)),
  mediumint: $ => seq(parametric_type($, $.keyword_mediumint), optional($._mysql_signedness)),

  smallint: $ => seq(parametric_type($, $.keyword_smallint), optional($._mysql_signedness)),
  int: $ => seq(parametric_type($, $.keyword_int), optional($._mysql_signedness)),
  bigint: $ => seq(parametric_type($, $.keyword_bigint), optional($._mysql_signedness)),

  float: $ => seq(parametric_type($, $.keyword_float, ['precision']), optional($._mysql_signedness)),

  double: $ => seq(choice(
    make_keyword("float8"),
    parametric_type($, $.keyword_double, ['precision', 'scale']),
    parametric_type($, seq($.keyword_double, $.keyword_precision), ['precision', 'scale']),
    parametric_type($, $.keyword_real, ['precision', 'scale']),
  ), optional($._mysql_signedness)),

  decimal: $ => seq(choice(
    parametric_type($, $.keyword_decimal, ['precision']),
    parametric_type($, $.keyword_decimal, ['precision', 'scale']),
  ), optional($._mysql_signedness)),
  numeric: $ => seq(choice(
    parametric_type($, $.keyword_numeric, ['precision']),
    parametric_type($, $.keyword_numeric, ['precision', 'scale']),
  ), optional($._mysql_signedness)),

  // The base _type, verbatim, plus TINYINT and MEDIUMINT. The numeric
  // rules above already carry the optional signedness suffix, so no
  // second suffix is added here.
  _type: $ => prec.left(
    seq(
      choice(
        $.keyword_boolean,
        $.bit,
        $.binary,
        $.varbinary,

        $.smallint,
        $.int,
        $.bigint,
        $.tinyint,
        $.mediumint,
        $.decimal,
        $.numeric,
        $.double,
        $.float,

        $.char,
        $.varchar,
        $.nchar,
        $.nvarchar,

        $.keyword_date,
        $.time,
        $.timestamp,
        $.keyword_interval,

        $.keyword_json,
        $.keyword_xml,
        $.keyword_string,

        $.enum,

        field('custom_type', $.object_reference)
      ),
      optional($.array_size_definition)
    ),
  ),

};

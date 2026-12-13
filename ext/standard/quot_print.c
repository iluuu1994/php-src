/*
   +----------------------------------------------------------------------+
   | Copyright © The PHP Group and Contributors.                          |
   +----------------------------------------------------------------------+
   | This source file is subject to the Modified BSD License that is      |
   | bundled with this package in the file LICENSE, and is available      |
   | through the World Wide Web at <https://www.php.net/license/>.        |
   |                                                                      |
   | SPDX-License-Identifier: BSD-3-Clause                                |
   +----------------------------------------------------------------------+
   | Author: Kirill Maximov <kir@actimind.com>                            |
   +----------------------------------------------------------------------+
 */

#include "php.h"
#include "quot_print.h"

#define PHP_QPRINT_MAXL 75
#define PHP_QPRINT_RUST_FAILURE SIZE_MAX

extern size_t php_quoted_printable_decode_rust(const unsigned char *input, size_t input_len,
	unsigned char *output, size_t output_capacity, zend_string *output_owner);
extern size_t php_quot_print_encode_rust(const unsigned char *input, size_t input_len,
	unsigned char *output, size_t output_capacity, zend_string *output_owner);

PHPAPI zend_string *php_quot_print_encode(const unsigned char *str, size_t length) /* {{{ */
{
	zend_string *ret = zend_string_safe_alloc(3,
		(length + (((3 * length)/(PHP_QPRINT_MAXL-9)) + 1)), 0, 0);
	size_t encoded_len = php_quot_print_encode_rust(str, length,
		(unsigned char *) ZSTR_VAL(ret), ZSTR_LEN(ret), ret);

	if (UNEXPECTED(encoded_len == PHP_QPRINT_RUST_FAILURE)) {
		zend_error_noreturn(E_ERROR, "Rust quoted-printable encoder output buffer is too small");
	}

	ZSTR_VAL(ret)[encoded_len] = '\0';
	ret = zend_string_truncate(ret, encoded_len, 0);
	return ret;
}
/* }}} */

/*
*
* Decoding  Quoted-printable string.
*
*/
/* {{{ Convert a quoted-printable string to an 8 bit string */
PHP_FUNCTION(quoted_printable_decode)
{
	zend_string *arg1;
	zend_string *str_out;
	size_t len;

	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_STR(arg1)
	ZEND_PARSE_PARAMETERS_END();

	len = ZSTR_LEN(arg1);
	if (len == 0) {
		/* shortcut */
		RETURN_EMPTY_STRING();
	}

	str_out = zend_string_alloc(len, 0);
	len = php_quoted_printable_decode_rust((unsigned char *) ZSTR_VAL(arg1), len,
		(unsigned char *) ZSTR_VAL(str_out), ZSTR_LEN(str_out), str_out);
	if (UNEXPECTED(len == PHP_QPRINT_RUST_FAILURE)) {
		zend_error_noreturn(E_ERROR, "Rust quoted-printable decoder output buffer is too small");
	}
	ZSTR_VAL(str_out)[len] = '\0';
	ZSTR_LEN(str_out) = len;

	RETVAL_NEW_STR(str_out);
}
/* }}} */

/* {{{ */
PHP_FUNCTION(quoted_printable_encode)
{
	zend_string *str;
	zend_string *new_str;

	ZEND_PARSE_PARAMETERS_START(1, 1)
		Z_PARAM_STR(str)
	ZEND_PARSE_PARAMETERS_END();

	if (!ZSTR_LEN(str)) {
		RETURN_EMPTY_STRING();
	}

	new_str = php_quot_print_encode((unsigned char *)ZSTR_VAL(str), ZSTR_LEN(str));
	RETURN_STR(new_str);
}
/* }}} */

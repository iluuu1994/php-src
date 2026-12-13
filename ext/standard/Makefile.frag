$(srcdir)/var_unserializer.c: $(srcdir)/var_unserializer.re
	@(cd $(top_srcdir); $(RE2C) $(RE2C_FLAGS) -b -o ext/standard/var_unserializer.c ext/standard/var_unserializer.re)

$(srcdir)/url_scanner_ex.c: $(srcdir)/url_scanner_ex.re
	@(cd $(top_srcdir); $(RE2C) $(RE2C_FLAGS) -b -o ext/standard/url_scanner_ex.c	ext/standard/url_scanner_ex.re)

$(builddir)/info.lo: $(builddir)/../../main/build-defs.h

$(builddir)/basic_functions.lo: $(top_srcdir)/Zend/zend_language_parser.h

-include $(builddir)/quot_print_rust.dep
$(builddir)/libquot_print_rust.a: $(srcdir)/quot_print.rs $(top_srcdir)/Zend/zend_string.rs $(top_srcdir)/Zend/zend_string_rust.cfg
	zend_cfg=$$($(CPP) $(COMMON_FLAGS) $(CFLAGS_CLEAN) $(EXTRA_CFLAGS) -P -imacros zend.h -x c \
		-MMD -MP -MF $(builddir)/quot_print_rust.dep -MT $@ $(top_srcdir)/Zend/zend_string_rust.cfg) && \
	$(RUSTC) $(RUSTFLAGS) $$(printf '%s\n' "$$zend_cfg" | $(SED) -n '/^--cfg /p') --edition=2021 --crate-type=staticlib -C panic=abort -C opt-level=2 $< -o $@

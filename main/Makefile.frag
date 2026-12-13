-include $(builddir)/php_rust.dep $(builddir)/php_rust_cfg.dep
$(builddir)/libphp_rust.a: $(srcdir)/php_rust.rs $(top_srcdir)/Zend/zend_string_rust.cfg
	zend_cfg=$$($(CPP) $(COMMON_FLAGS) $(CFLAGS_CLEAN) $(EXTRA_CFLAGS) -P -imacros zend.h -x c \
		-MMD -MP -MF $(builddir)/php_rust_cfg.dep -MT $@ $(top_srcdir)/Zend/zend_string_rust.cfg) && \
	$(RUSTC) $(RUSTFLAGS) $$(printf '%s\n' "$$zend_cfg" | $(SED) -n '/^--cfg /p') \
		--edition=2021 --crate-type=staticlib -C panic=abort -C opt-level=2 \
		--emit=link,dep-info=$(builddir)/php_rust.dep $< -o $@

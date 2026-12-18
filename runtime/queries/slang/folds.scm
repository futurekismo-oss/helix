; Fold ranges for slang.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (compound_statement)
  (declaration_list)
  (enum_specifier)
  (enumerator_list)
  (expression_statement)
  (extension_specifier)
  (field_declaration_list)
  (function_definition)
  (init_declarator)
  (interface_specifier)
  (parameter_list)
  (struct_specifier)
  (union_specifier)
] @fold

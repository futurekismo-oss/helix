; Fold ranges for slisp.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (decons_list)
  (external_definition)
  (function_definition)
  (macro_definition)
  (parameters)
  (quasi_list)
  (use_module)
  (use_module_global)
  (use_module_select)
  (val_definition)
] @fold

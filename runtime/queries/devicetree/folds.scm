; Fold ranges for devicetree.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (omit_if_no_ref)
  (preproc_else)
  (preproc_function_def)
  (preproc_if)
  (preproc_params)
] @fold

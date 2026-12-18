; Fold ranges for nasm.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (body)
  (preproc_multiline_macro)
  (struc_declaration)
  (struc_declaration_body)
  (struc_instance)
  (struc_instance_body)
] @fold

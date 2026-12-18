; Fold ranges for vala.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (class_declaration)
  (creation_method_declaration)
  (interface_declaration)
  (method_declaration)
  (struct_declaration)
] @fold

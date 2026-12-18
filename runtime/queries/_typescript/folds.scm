; Fold ranges for _typescript.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (enum_declaration)
  (interface_declaration)
  (object_type)
  (type_alias_declaration)
] @fold

; Fold ranges for sourcepawn.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (alias_declaration)
  (enum_struct)
  (enum_struct_method)
  (function_definition)
  (methodmap)
  (methodmap_method)
  (methodmap_method_constructor)
  (methodmap_method_destructor)
  (methodmap_property_method)
] @fold

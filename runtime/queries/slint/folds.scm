; Fold ranges for slint.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anon_struct_block)
  (assignment_block)
  (block)
  (callback_event)
  (component_definition)
  (enum_block)
  (enum_definition)
  (function_definition)
  (global_block)
  (global_definition)
  (imperative_block)
  (property)
  (struct_block)
  (struct_definition)
] @fold

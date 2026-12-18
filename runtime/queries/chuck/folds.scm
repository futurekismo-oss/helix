; Fold ranges for chuck.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (array_identifier)
  (block)
  (class_definition)
  (class_instantiation)
  (do_loop)
  (doc_comment)
  (for_each_loop)
  (for_loop)
  (function_definition)
  (loop)
  (method_definition)
  (overload_definition)
  (reference_declaration)
  (statement)
  (variable_declaration)
] @fold

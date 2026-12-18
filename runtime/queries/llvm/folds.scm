; Fold ranges for llvm.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array_type)
  (array_vector_body)
  (define)
  (function_body)
  (instruction)
  (packed_struct_type)
  (struct_body)
  (struct_type)
  (vector_type)
] @fold

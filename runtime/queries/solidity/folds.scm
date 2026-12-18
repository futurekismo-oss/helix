; Fold ranges for solidity.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (constructor_definition)
  (enum_declaration)
  (fallback_receive_definition)
  (function_definition)
  (struct_declaration)
  (yul_block)
  (yul_function_definition)
] @fold

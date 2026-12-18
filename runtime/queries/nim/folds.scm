; Fold ranges for nim.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (converter_declaration)
  (defer)
  (elif_branch)
  (else_branch)
  (except_branch)
  (finally_branch)
  (for)
  (func_declaration)
  (if)
  (iterator_declaration)
  (macro_declaration)
  (method_declaration)
  (of_branch)
  (proc_declaration)
  (static_statement)
  (symbol_declaration)
  (template_declaration)
  (try)
  (type_declaration)
  (when)
  (while)
] @fold

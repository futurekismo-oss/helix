; Fold ranges for ruby.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (array)
  (begin)
  (block)
  (call)
  (case)
  (class)
  (do_block)
  (hash)
  (if)
  (method)
  (module)
  (singleton_class)
  (singleton_method)
] @fold

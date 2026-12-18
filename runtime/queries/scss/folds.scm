; Fold ranges for scss.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (apply_statement)
  (arguments)
  (at_root_statement)
  (block)
  (charset_statement)
  (class_selector)
  (debug_statement)
  (declaration)
  (each_statement)
  (else_clause)
  (else_if_clause)
  (error_statement)
  (extend_statement)
  (for_statement)
  (forward_statement)
  (function_statement)
  (if_clause)
  (if_statement)
  (import_statement)
  (include_statement)
  (keyframe_block)
  (keyframe_block_list)
  (keyframes_statement)
  (media_statement)
  (mixin_statement)
  (namespace_statement)
  (parameters)
  (pseudo_class_selector)
  (return_statement)
  (rule_set)
  (supports_statement)
  (use_statement)
  (warn_statement)
  (while_statement)
] @fold

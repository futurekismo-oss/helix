; Fold ranges for less.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (block)
  (charset_statement)
  (class_name)
  (class_selector)
  (declaration)
  (each_statement)
  (extend_statement)
  (function_name)
  (import_statement)
  (keyframe_block)
  (keyframe_block_list)
  (keyframes_statement)
  (list_value)
  (media_statement)
  (mixin_definition)
  (mixin_statement)
  (namespace_selector)
  (namespace_statement)
  (parameters)
  (plugin_statement)
  (postcss_statement)
  (pseudo_class_selector)
  (rule_set)
  (supports_statement)
] @fold

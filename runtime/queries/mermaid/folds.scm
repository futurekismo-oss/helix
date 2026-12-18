; Fold ranges for mermaid.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (class_annotation_line)
  (class_generics)
  (class_method_line)
  (class_name)
  (class_relation)
  (class_stmt_annotation)
  (class_stmt_class)
  (class_stmt_method)
  (class_stmt_relation)
  (diagram_class)
  (er_stmt_entity_block)
  (er_stmt_entity_block_inner)
  (gantt_stmt_section)
  (sequence_stmt_loop)
  (sequence_stmt_loop_inner)
  (state_composite_body)
] @fold

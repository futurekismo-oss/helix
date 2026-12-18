; Fold ranges for cylc.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (graph_section)
  (graph_setting)
  (line_continuation)
  (runtime_section)
  (setting)
  (sub_section_1)
  (sub_section_2)
  (task_section)
  (top_section)
] @fold

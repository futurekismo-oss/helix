; Fold ranges for fennel.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (case_catch)
  (case_form)
  (case_guard)
  (case_guard_or_special)
  (case_pair)
  (case_try_form)
  (for_form)
  (for_iter_body)
  (if_form)
  (if_pair)
  (iter_body)
  (list)
  (list_binding)
  (match_try_form)
  (multi_symbol_method)
  (sequence_arguments)
  (set_form)
  (table)
  (table_binding)
  (table_binding_pair)
  (table_metadata)
  (table_metadata_pair)
  (table_pair)
] @fold

; Fold ranges for yara.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (condition_section)
  (import_statement)
  (include_statement)
  (meta_definition)
  (meta_section)
  (rule_body)
  (rule_definition)
  (string_definition)
  (string_set)
  (strings_section)
  (tag_list)
] @fold

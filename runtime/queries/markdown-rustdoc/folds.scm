; Fold ranges for markdown-rustdoc.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block_quote)
  (fenced_code_block)
  (html_block)
  (indented_code_block)
  (link_reference_definition)
  (list)
  (pipe_table)
  (pipe_table_delimiter_cell)
  (pipe_table_delimiter_row)
  (pipe_table_row)
  (section)
] @fold

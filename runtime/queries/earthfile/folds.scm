; Fold ranges for earthfile.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (do_command)
  (elif_block)
  (else_block)
  (for_command)
  (function_command)
  (function_ref)
  (if_command)
  (set_command)
  (string_array)
  (target)
  (target_ref_with_build_args)
  (try_command)
  (with_docker_command)
] @fold

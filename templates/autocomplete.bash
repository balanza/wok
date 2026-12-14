_wok_completion() {
  local cur="${COMP_WORDS[COMP_CWORD]}"
  local has_w=0
  local project_arg=""
  local i

  # Check if -w or --worktree is on the command line
  for (( i=1; i < COMP_CWORD; i++ )); do
    if [[ "${COMP_WORDS[$i]}" == "-w" || "${COMP_WORDS[$i]}" == "--worktree" ]]; then
      has_w=1
      break
    fi
  done

  if [[ $has_w -eq 1 ]]; then
    # Find the project argument (first positional arg, before -w)
    for (( j=1; j < i; j++ )); do
      if [[ "${COMP_WORDS[$j]}" != -* ]]; then
        project_arg="${COMP_WORDS[$j]}"
        break
      fi
    done

    # Complete worktree names
    local worktree_list
    if [[ -n "$project_arg" ]]; then
      worktree_list=$("__WOK_BINARY_PATH__" "$project_arg" -w 2>/dev/null)
    else
      worktree_list=$("__WOK_BINARY_PATH__" -w 2>/dev/null)
    fi

    if [[ -n "$worktree_list" ]]; then
      COMPREPLY=($(compgen -W "$worktree_list" -- "$cur"))
    else
      COMPREPLY=()
      echo ""
      echo "no worktrees found (a new one will be created)"
    fi
    return
  fi

  # Projects fzf-matching the typed word, best first
  local IFS=$'\n'
  COMPREPLY=($("__WOK_BINARY_PATH__" --complete "$cur" 2>/dev/null))
  (( ${#COMPREPLY[@]} > 1 )) || return

  # Several matches: pick one with fzf when it is installed
  if command -v fzf >/dev/null 2>&1; then
    local pick
    pick=$("__WOK_BINARY_PATH__" --complete "" 2>/dev/null |
      fzf --height 40% --scheme path --prompt 'wok> ' --query "$cur")
    if [[ -n "$pick" ]]; then
      COMPREPLY=("$pick")
    else
      COMPREPLY=()
    fi
    # Redraw the command line fzf drew over, as fzf's own completion does:
    # the terminal answers \e[5n with \e[0n, bound to redraw-current-line
    bind '"\e[0n": redraw-current-line' 2>/dev/null
    printf '\e[5n'
    return
  fi

  # No fzf: keep the matches that start with the typed word when there are
  # any, so readline can extend the word to their common prefix.
  local m prefix=()
  for m in "${COMPREPLY[@]}"; do
    [[ "$m" == "$cur"* ]] && prefix+=("$m")
  done
  if (( ${#prefix[@]} )); then
    COMPREPLY=("${prefix[@]}")
    return
  fi

  # Otherwise readline would replace the word with the matches' common
  # prefix ("infra-k" -> "zextras/infra-"). Offering the typed word too
  # empties that prefix, so the word stays; `wok <word>` resolves it
  # fuzzily anyway.
  # SIMPLIFIED: a word sharing its first characters with every match
  # ("zextras/ik3s") is still cut back to that shared part; fzf avoids it.
  COMPREPLY+=("$cur")
}

# nosort keeps the best match first; bash < 4.4 does not have it
complete -o nosort -F _wok_completion wok 2>/dev/null || complete -F _wok_completion wok

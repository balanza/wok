#compdef wok

_wok() {
  local -a projects
  local -a worktrees
  local w_idx project_arg

  # Check if -w or --worktree is on the command line
  w_idx=${words[(I)-w]}
  if (( ! w_idx )); then
    w_idx=${words[(I)--worktree]}
  fi

  if (( w_idx )); then
    # Find the project argument (first positional arg, before -w)
    project_arg=""
    for (( i=2; i < w_idx; i++ )); do
      if [[ "${words[$i]}" != -* ]]; then
        project_arg="${words[$i]}"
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
      worktrees=(${(f)worktree_list})
      _describe 'worktree' worktrees
    else
      _message 'no worktrees found (a new one will be created)'
    fi
    return
  fi

  # Projects fzf-matching the typed word, best first
  local query="$PREFIX$SUFFIX" pick
  projects=(${(f)"$("__WOK_BINARY_PATH__" --complete "$query" 2>/dev/null)"})
  (( ${#projects} )) || return 1

  # Several matches: pick one with fzf when it is installed. Full screen
  # (no --height) draws on the alternate screen, so the terminal never
  # scrolls and the command line stays where it was.
  if (( ${#projects} > 1 && $+commands[fzf] )); then
    pick=$("__WOK_BINARY_PATH__" --complete "" 2>/dev/null |
      fzf --scheme path --prompt 'wok> ' --query "$query")
    [[ -n "$pick" ]] || return 1
    projects=("$pick")
  fi

  # No fzf: keep the matches that start with the typed word when there are
  # any, so zsh can extend the word to their common prefix. Otherwise zsh
  # would cut the word back to the matches' common prefix ("infra-k" ->
  # "zextras/infra-"): menu completion inserts the best match instead and
  # TAB cycles through the rest.
  local -a prefixed
  prefixed=(${(M)projects:#${(b)query}*})
  if (( ${#prefixed} )); then
    projects=("${prefixed[@]}")
  else
    compstate[insert]=menu
  fi

  # -U: wok already matched, so zsh must not filter by prefix; -V: keep the
  # ranking instead of sorting
  compadd -U -V projects -- "${projects[@]}"
}

_wok "$@"

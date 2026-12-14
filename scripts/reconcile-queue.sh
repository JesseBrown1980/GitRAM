#!/usr/bin/env bash
# Explicit operator-run queue reconciliation. Dry-run by default.
# Requires authenticated gh (Actions write for --apply), jq, bash.
set -euo pipefail
mode=dry-run
case "${1:-}" in
  "") ;;
  --apply) mode=apply ;;
  *) echo "usage: bash scripts/reconcile-queue.sh [--apply]" >&2; exit 2 ;;
esac
root="$(cd "$(dirname "$0")/.." && pwd)"
manifest="$root/receipts/queue-candidates-20261214.tsv"
command -v gh >/dev/null
command -v jq >/dev/null
gh auth status >/dev/null
eligible=0
cancelled=0
skipped=0
inspect() {
  local repo="$1" branch="$2" oldsha="$3" newsha="$4" oldid="$5" newid="$6"
  local old new head compare jobs artifacts escaped
  escaped="$(jq -rn --arg v "$branch" '$v|@uri')" || return 1
  head="$(gh api "repos/$repo/branches/$escaped" --jq .commit.sha)" || return 1
  [[ "$head" == "$newsha" ]] || return 1
  compare="$(gh api "repos/$repo/compare/$oldsha...$newsha")" || return 1
  jq -e '.status=="ahead" and .behind_by==0' <<<"$compare" >/dev/null || return 1
  old="$(gh api "repos/$repo/actions/runs/$oldid")" || return 1
  new="$(gh api "repos/$repo/actions/runs/$newid")" || return 1
  jq -en --argjson o "$old" --argjson n "$new" --arg b "$branch" --arg a "$oldsha" --arg c "$newsha" '
    ($o.status=="queued") and
    ($o.head_branch==$b and $n.head_branch==$b and $o.head_sha==$a and $n.head_sha==$c) and
    ($o.workflow_id==$n.workflow_id and $o.name==$n.name and $o.event==$n.event) and
    (["No floating point","No floating point, compiled level","No floating point, base gate","Docs integrity (control characters and relative links)","Integer tools","Native HEB-C Rust 1.81 finite gauge verification","YM4 source pin unfiltered regression"]|index($o.name)!=null) and
    ($n.status=="queued" or $n.status=="in_progress" or ($n.status=="completed" and $n.conclusion=="success"))
  ' >/dev/null || return 1
  jobs="$(gh api "repos/$repo/actions/runs/$oldid/jobs?filter=latest&per_page=100")" || return 1
  jq -e '.total_count==(.jobs|length) and all(.jobs[]; (.status=="queued" or .status=="requested" or .status=="waiting") and (.started_at==null))' <<<"$jobs" >/dev/null || return 1
  artifacts="$(gh api "repos/$repo/actions/runs/$oldid/artifacts?per_page=1")" || return 1
  jq -e '.total_count==0' <<<"$artifacts" >/dev/null || return 1
}
while IFS=$'\t' read -r repo branch oldsha newsha oldid newid; do
  [[ "$repo" == \#* || -z "$repo" ]] && continue
  if ! inspect "$repo" "$branch" "$oldsha" "$newsha" "$oldid" "$newid"; then
    printf 'PRESERVE\t%s\t%s\tlive checks not satisfied\n' "$repo" "$oldid"
    skipped=$((skipped+1))
    continue
  fi
  eligible=$((eligible+1))
  printf 'ELIGIBLE\t%s\t%s\treplacement=%s\n' "$repo" "$oldid" "$newid"
  if [[ "$mode" == apply ]]; then
    # Recheck immediately before mutation. GitHub has no atomic status-conditional cancel.
    if inspect "$repo" "$branch" "$oldsha" "$newsha" "$oldid" "$newid" &&
       gh api -X POST "repos/$repo/actions/runs/$oldid/cancel" >/dev/null; then
      printf 'CANCEL_REQUEST_ACCEPTED\t%s\t%s\n' "$repo" "$oldid"
      cancelled=$((cancelled+1))
    else
      printf 'PRESERVE\t%s\t%s\tcancel not accepted or state changed\n' "$repo" "$oldid"
      skipped=$((skipped+1))
    fi
  fi
done < "$manifest"
printf 'GITRAM_QUEUE|mode=%s|eligible=%s|cancel_requests=%s|preserved=%s\n' "$mode" "$eligible" "$cancelled" "$skipped"

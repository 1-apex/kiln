#!/usr/bin/env bash
set -u

draft=${DRAFT:-}
docs_only=${DOCS_ONLY:-}
red=()

case $draft in
    false | '') ;;
    *) red+=("DRAFT=$draft") ;;
esac
case $docs_only in
    true | false) ;;
    *) red+=("DOCS_ONLY=$docs_only") ;;
esac

read -r -d '' -a entries <<< "${RESULTS:-}"
[ ${#entries[@]} -gt 0 ] || red+=("RESULTS=")
changed=
for entry in ${entries[@]+"${entries[@]}"}; do
    case $entry in
        changes=success) changed=1 ;;
        *=success) ;;
        changes=*) red+=("$entry") ;;
        *=skipped) [ "$docs_only" = true ] || red+=("$entry") ;;
        *) red+=("$entry") ;;
    esac
done
[ "$docs_only" != true ] || [ -n "$changed" ] || red+=("changes is not success")

if [ ${#red[@]} -gt 0 ]; then
    printf 'ci result is red: %s\n' "${red[@]}"
    exit 1
fi
echo "ci result is green"

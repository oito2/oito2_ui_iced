#!/usr/bin/env bash
# Copyright (C) 2026  OITO2
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <https://www.gnu.org/licenses/>.

# Copies the conformance vectors that the crates run from a release of the
# OITO2 UI specification.
#
# Usage: tools/sync-conformance.sh <oito2_ui checkout> <tag>
#
# Reads the files of the tag with `git show`, so the checkout may be on any
# branch. Writes the suites listed below to the tests/vectors/ of the crate
# that runs them, and index.json and source.json (the repository, tag and
# commit of the copies) to crates/oito2_ui_iced/tests/vectors/. Fails when the
# release has a suite in neither list, so a new rule is not missed.
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: $0 <oito2_ui checkout> <tag>" >&2
  exit 2
fi
product="$1"
tag="$2"
crates="$(cd "$(dirname "$0")/.." && pwd)/crates"
main="$crates/oito2_ui_iced/tests/vectors"

# The suites, each with the crate that runs it.
suites=(
  "oito2_ui_iced adaptation/component-form"
  "oito2_ui_iced adaptation/sheet-size"
  "oito2_ui_iced collections/group-order"
  "oito2_ui_iced collections/page-move"
  "oito2_ui_iced collections/reorder"
  "oito2_ui_iced color/format-hex"
  "oito2_ui_iced color/parse-hex"
  "oito2_ui_iced dates/format-date"
  "oito2_ui_iced dates/format-time"
  "oito2_ui_iced dates/parse-date"
  "oito2_ui_iced dates/parse-time"
  "oito2_ui_iced dates/week-number"
  "oito2_ui_iced files/mime-icon"
  "oito2_ui_iced format/bytes"
  "oito2_ui_iced format/compact-number"
  "oito2_ui_iced format/duration"
  "oito2_ui_iced format/number"
  "oito2_ui_iced format/parse-number"
  "oito2_ui_iced format/relative-time"
  "oito2_ui_iced l10n/locale-fallback"
  "oito2_ui_iced l10n/messages"
  "oito2_ui_iced layout/divider-drag"
  "oito2_ui_iced layout/master-detail"
  "oito2_ui_iced layout/navigation-style"
  "oito2_ui_iced layout/pane-size"
  "oito2_ui_iced layout/tap-target"
  "oito2_ui_iced password/strength"
  "oito2_ui_iced schemes/base"
  "oito2_ui_iced search/fold"
  "oito2_ui_iced search/highlight"
  "oito2_ui_iced search/rank-commands"
  "oito2_ui_iced shortcuts/dispatch"
  "oito2_ui_iced shortcuts/event-key"
  "oito2_ui_iced shortcuts/label"
  "oito2_ui_iced shortcuts/match"
  "oito2_ui_iced shortcuts/parse"
  "oito2_ui_iced widgets/alert-stack"
  "oito2_ui_iced widgets/avatar"
  "oito2_ui_iced widgets/breadcrumb"
  "oito2_ui_iced widgets/column-move"
  "oito2_ui_iced widgets/column-widths"
  "oito2_ui_iced widgets/info-severity"
  "oito2_ui_iced widgets/pagination"
  "oito2_ui_iced widgets/sort-cycle"
  "oito2_ui_iced widgets/sparkline"
  "oito2_ui_iced widgets/tour-placement"
  "oito2_ui_iced widgets/usage-bar"
  "oito2_ui_iced widgets/visible-columns"
  "oito2_ui_iced widgets/week-schedule-day-order"
  "oito2_ui_iced widgets/week-schedule-index"
  "oito2_ui_iced_extras qr/encode"
  "oito2_ui_iced_files files/accept"
  "oito2_ui_iced_syntax files/gitignore-match"
  "oito2_ui_iced_syntax files/gitignore-trim"
  "oito2_ui_iced_syntax syntax/scope-roles"
  "oito2_ui_iced_themes schemes/presets"
  "oito2_ui_iced_themes schemes/selection"
)

# The suites that oito2_ui_platform runs, since the crates use its code.
platform_suites=(
  color/contrast-ensure
  color/contrast-ratio
  color/foreground-for
  platform/desktop-environment
  platform/platform-flags
  platform/system-settings
  platform/system-settings-fallback
  window/button-layout-default
  window/button-layout-gnome
  window/button-layout-kde
  window/button-layout-xfwm
  window/control-style
)

commit="$(git -C "$product" rev-parse --verify --quiet "refs/tags/$tag^{commit}")" || {
  echo "error: no tag $tag in $product" >&2
  exit 1
}

unlisted="$(LC_ALL=C comm -23 \
  <(git -C "$product" show "$commit:conformance/index.json" | jq -r '.suites[]' | LC_ALL=C sort) \
  <(printf '%s\n' "${suites[@]##* }" "${platform_suites[@]}" | LC_ALL=C sort))"
if [[ -n "$unlisted" ]]; then
  echo "error: suites of $tag in neither list of $0:" >&2
  echo "$unlisted" >&2
  exit 1
fi

# copy <target folder> <file>
copy() {
  mkdir -p "$(dirname "$1/$2")"
  git -C "$product" show "$commit:conformance/$2" > "$1/$2"
}

copy "$main" index.json
for entry in "${suites[@]}"; do
  read -r crate suite <<< "$entry"
  copy "$crates/$crate/tests/vectors" "$suite.json"
done
cat > "$main/source.json" <<JSON
{
  "repository": "oito2/oito2_ui",
  "tag": "$tag",
  "commit": "$commit"
}
JSON
echo "copied ${#suites[@]} suites of $tag ($commit)"

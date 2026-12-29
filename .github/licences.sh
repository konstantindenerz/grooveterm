#!/bin/sh
# Prints the licences of all crates that end up in the program for a target.
set -e
cargo metadata --locked --format-version 1 --filter-platform "$1" |
    jq -r '.packages[] | select(.source) | [.name, .version, .license, (.manifest_path | rtrimstr("/Cargo.toml"))] | @tsv' |
    while IFS="$(printf '\t')" read -r name version licence dir; do
        printf '\n==== %s %s (%s)\n\n' "$name" "$version" "$licence"
        find "$dir" -maxdepth 1 -type f \( -iname 'licen[sc]e*' -o -iname 'copying*' -o -iname 'notice*' \) -exec cat {} +
    done

#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec cargo install --locked --path "$project_root" "$@"

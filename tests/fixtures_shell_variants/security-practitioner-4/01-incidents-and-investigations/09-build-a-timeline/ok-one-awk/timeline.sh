#!/usr/bin/env bash
set -eu
user=$1
cat badge.log auth.log proxy.log | tr -d '\r' |
    awk -v u="$user" '$4 == "user=" u || $7 == u || $3 == u' | sort

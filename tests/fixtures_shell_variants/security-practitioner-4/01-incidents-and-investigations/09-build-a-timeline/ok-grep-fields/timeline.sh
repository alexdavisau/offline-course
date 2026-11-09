#!/usr/bin/env bash
set -eu
user=$1
{
    tr -d '\r' <badge.log | grep " user=$user " || true
    tr -d '\r' <auth.log | grep " for $user from " || true
    tr -d '\r' <proxy.log | grep -E "^[^ ]+ [^ ]+ $user " || true
} | sort

#!/usr/bin/env bash
set -eu
user=$1
{
    tr -d '\r' <badge.log | awk -v u="user=$user" '$4 == u'
    tr -d '\r' <auth.log | awk -v u="$user" '$7 == u'
    tr -d '\r' <proxy.log | awk -v u="$user" '$3 == u'
} | sort | cut -d ' ' -f 1-3

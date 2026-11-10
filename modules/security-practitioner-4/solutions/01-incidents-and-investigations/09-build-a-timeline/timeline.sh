#!/usr/bin/env bash
# timeline.sh USER prints every line about USER from badge.log,
# auth.log and proxy.log, each line whole, in time order.
set -eu
user=$1
{
    tr -d '\r' <badge.log | awk -v u="user=$user" '$4 == u'
    tr -d '\r' <auth.log | awk -v u="$user" '$7 == u'
    tr -d '\r' <proxy.log | awk -v u="$user" '$3 == u'
} | sort

#!/usr/bin/env bash
set -eu
user=$1
{
    grep -hw "$user" badge.log auth.log proxy.log | tr -d '\r'
} | sort

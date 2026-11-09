#!/usr/bin/env bash
set -eu
user=$1
{
    tr -d '\r' <badge.log | awk -v u="user=$user" '$4 == u'
} | sort

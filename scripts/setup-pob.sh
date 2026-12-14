#!/usr/bin/env bash
set -euo pipefail

POB_TAG="v0.26.0"
LUAJIT_COMMIT="2460b3ff93a1c955de3d62cfc825de7d68dc272e"  # the one PoB's own test image pins
LUA_UTF8_TAG="0.1.6"  # the version PoB's test image installs

VENDOR="$(cd "$(dirname "$0")/.." && pwd)/vendor"
POB="$VENDOR/PathOfBuilding-PoE2"
LUAJIT="$VENDOR/luajit"
UTF8="$VENDOR/lua-utf8"

clone_tag() {
	local url=$1 tag=$2 dir=$3
	if [ -d "$dir/.git" ]; then
		[ "$(git -C "$dir" describe --tags 2>/dev/null)" = "$tag" ] && return
		git -C "$dir" fetch --quiet --depth 1 origin tag "$tag"
		git -C "$dir" -c advice.detachedHead=false checkout --quiet "$tag"
		return
	fi
	git -c advice.detachedHead=false clone --depth 1 --branch "$tag" "$url" "$dir"
}

setup_pob() {
	clone_tag https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2 "$POB_TAG" "$POB"
	[ -f "$POB/LICENSE.md" ] || { echo "PoB LICENSE.md is missing" >&2; exit 1; }
}

setup_luajit() {
	if [ ! -d "$LUAJIT/.git" ]; then
		git clone https://github.com/LuaJIT/LuaJIT "$LUAJIT"
	fi
	git -C "$LUAJIT" -c advice.detachedHead=false checkout --quiet "$LUAJIT_COMMIT"
	make -C "$LUAJIT" --quiet
}

setup_utf8() {
	clone_tag https://github.com/starwing/luautf8 "$LUA_UTF8_TAG" "$UTF8"
	gcc -O2 -shared -fPIC -I"$LUAJIT/src" "$UTF8/lutf8lib.c" -o "$UTF8/lua-utf8.so"
}

mkdir -p "$VENDOR"
setup_pob
setup_luajit
setup_utf8
echo "PoB $POB_TAG ready in $VENDOR"

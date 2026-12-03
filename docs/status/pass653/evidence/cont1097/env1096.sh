cd /tmp/cf1087
export PATH=/tmp/rust1087/install/bin:$PATH CARGO_TARGET_DIR=/tmp/cf-target1087 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
step(){ local n=$1; shift; date -u +%FT%TZ > /tmp/$n.start; timeout 480 "$@" >/tmp/$n.log 2>&1; local rc=$?; echo "$rc" >/tmp/$n.exit; date -u +%FT%TZ >/tmp/$n.end; return "$rc"; }

#!/bin/sh
# Interpreter isolation for Labs lanes, using Docker CLI's documented run flags.
# Sourced after on_host, name and here have been defined by a lane.
#
# INTERPRETER_IMAGE: a name for the image, for a job that runs several lanes after each other. The first
# one builds it, the next ones start from it, and it stays. It is committed before any program runs, and
# each lane runs its programs in a new container of it, so no lane sees anything of another. Without
# it, each lane builds an image of its own and removes it.
setup_interpreter() {
  kind=$1
  image=${INTERPRETER_IMAGE:+$INTERPRETER_IMAGE-$kind}
  image=${image:-$name-image}
  if [ -z "${INTERPRETER_IMAGE:-}" ] || ! on_host "docker image inspect $image >/dev/null 2>&1"; then
    build_interpreter
  fi
  on_host "docker run -d --name $name --network none --cap-drop ALL --security-opt no-new-privileges --user 65534:65534 --env HOME=/w --workdir /w $image sleep 7200 >/dev/null"
}
build_interpreter() {
  builder=$name-build
  on_host "docker run -d --name $builder debian@sha256:c85a2732e97694ea77237c61304b3bb410e0e961dd6ee945997a06c788c545bb sleep 7200 >/dev/null"
  on_host "docker exec $builder sh -c 'rm -f /etc/apt/sources.list.d/*; \
    echo \"deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/20250815T000000Z trixie main\" > /etc/apt/sources.list; \
    apt-get update -qq'"
  if [ "$kind" = grbl ]; then
    packages='git=1:2.47.2-0.2 ca-certificates=20250419 gcc=4:14.2.0-1 make=4.4.1-2 libc6-dev=2.41-12'
  else
    packages='linuxcnc-uspace=1:2.9.4-2'
  fi
  on_host "docker exec $builder sh -c 'DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends $packages >/dev/null'" >&2
  if [ "$kind" = grbl ]; then
    on_host "docker exec -i $builder sh" < "$here/grbl-sim-build.sh" >&2
  fi
  on_host "docker exec $builder sh -c 'mkdir /w; chown 65534:65534 /w'"
  on_host "docker commit $builder $image >/dev/null"
  on_host "docker rm -f $builder >/dev/null"
}
cleanup_interpreter() {
  on_host "docker rm -f $name $name-build >/dev/null 2>&1" || true
  if [ -z "${INTERPRETER_IMAGE:-}" ]; then on_host "docker image rm $name-image >/dev/null 2>&1" || true; fi
}

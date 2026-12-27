---
issue: 1489
summary: "the Apache-image download in the site job's redirect check is its own step, tried again after a wait, and every docker failure prints what docker said; a wrong redirect is still not retried"
---

## CamCraftLabs#1489 - CI: the Apache image download is retried, and docker's words reach the log

**Decided.** `scripts/site/redirect_apache.py` downloads the image as a step of its own
(`docker pull httpd:2.4`), tried up to 4 times with 15 s waits between, before any container is
started. Every docker failure now prints what docker said (the command, its exit code, its stdout
and stderr) to stderr before the script ends with 1. The redirect checks themselves are unchanged:
one pass, no retry, so a wrong redirect still fails at once. Tests for the retry and the failure
output are in `scripts/site/test_redirect.py`, which the `site` job runs.

**Why.** At main 8acfc50fc the `site` job went red because `docker run` exited 125 after 3 s
(run 52161214392, job 161294354263): docker failed before the container started, likely the image
download, and the script kept docker's message to itself, so the log held only a Python traceback.
The download is the part that fails this way on a runner, and it is the part worth waiting for;
the redirect itself is what the step must prove, so retrying a wrong answer would hide the fault.
The same shape is already used for the live redirect check (`redirect_check.py moved --retry 30`,
CamCraftLabs#1301) and for curl in the workflows.

**Dropped.** *Retrying `docker run` or the whole step*: a wrong redirect would then take minutes to
fail, and a broken .htaccess could pass on a later try. *A separate CI step that only pulls*: the
same retry and reporting would then live in two places, and a local run would not get them.
*Docker's own `--retry` flags*: they cover the daemon's pulls, not a runner whose daemon is still
starting, and they do not print what docker said.

**Cost to change.** The tries and the wait are `PULL_TRIES` and `PULL_WAIT` in
`scripts/site/redirect_apache.py`; the report of a failure is `_report`. A test compares the
behaviour, so a change must keep the pull retried and the checks unretried.

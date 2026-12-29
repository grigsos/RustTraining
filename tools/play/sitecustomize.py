"""Python loads this just before an example starts. The same job as started.c."""

import os
import time

try:
    with open(os.environ["PLAY_STARTED"], "x") as file:
        file.write(repr(time.clock_gettime(time.CLOCK_MONOTONIC)))
except (KeyError, OSError):
    pass

# SPDX-License-Identifier: MPL-2.0

import subprocess
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

import pytest

import meteorjson

from .util import IS_FREETHREADING


@pytest.mark.skipif(not IS_FREETHREADING, reason="requires free-threaded CPython")
def test_import_preserves_disabled_gil() -> None:
    """Check default import behavior without a forced PYTHON_GIL setting."""
    subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import sys; assert not sys._is_gil_enabled(); "
                "import meteorjson; assert not sys._is_gil_enabled()"
            ),
        ],
        check=True,
        timeout=30,
    )


def test_concurrent_round_trips() -> None:
    """Exercise first UTF-8 access, shared containers and per-thread exceptions."""
    workers = 8
    start = threading.Barrier(workers, timeout=10)
    shared = {"": [None, True, 1.25], "雪": ["☀" * n for n in range(1, 100)]}
    raw = bytearray('{"é":1,"é":2}', "utf-8")
    view = memoryview(raw)

    def exercise(worker: int) -> None:
        start.wait()
        for _ in range(100):
            value = [worker, shared]
            encoded = meteorjson.dumps(value, option=meteorjson.OPT_SORT_KEYS)
            assert meteorjson.loads(encoded) == value
            assert meteorjson.loads(view) == {"é": 2}
            with pytest.raises(meteorjson.JSONDecodeError) as error:
                meteorjson.loads(bytearray(f"[{worker},", "ascii"))
            assert error.value.doc == f"[{worker},"

    with ThreadPoolExecutor(max_workers=workers) as pool:
        list(pool.map(exercise, range(workers)))
    view.release()
    raw.clear()

"""Recorded advisor sessions, replayed through the mirror (GH #2214).

Each fixture is one session's messages as the advisor records them
(``requests-*.jsonl.gz``; the shipped advisor records every live session to
``<app data>/logs/requests/``). The replay needs no game, only the engine.
"""

from __future__ import annotations

from pathlib import Path

import mod_host_drift as drift
import pytest

FIXTURES = Path(__file__).parent / "fixtures" / "mod_host_drift"


@pytest.mark.parametrize("corpus", sorted(p.name for p in FIXTURES.glob("*.jsonl.gz")))
def test_recorded_session_replays_clean(corpus):
    """A recorded session the mirror drifted on stays followed (GH #2214).

    Ironclad-5 desynced 12 times on #2226 (picks other than a discard),
    Silent-4 4 times on #2224 (one of several copies discarded). A drift a
    sweep or a live recording finds is added here as its ``.jsonl.gz``.
    """
    rep = drift.replay_corpus(FIXTURES / corpus, card_select_sims=8)
    assert rep.stats.get("seeds") == 1, rep.summary()
    assert rep.desyncs == 0, rep.summary()
    assert rep.clean, rep.summary()

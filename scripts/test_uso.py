#!/usr/bin/env python3
"""Prova di `uso.e_attesa` e del conteggio «senza attese»: `python3 scripts/test_uso.py`."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import uso


def bash(c):
    return uso.e_attesa("Bash", {"command": c})


class Attese(unittest.TestCase):
    def test_solo_attesa(self):
        self.assertTrue(bash("sleep 60"))
        self.assertTrue(bash("cd /x && until ! pgrep -f cargo; do sleep 5; done"))
        self.assertTrue(bash("while pgrep -x cargo >/dev/null; do sleep 2; done"))
        self.assertTrue(bash("scripts/agent/attendi.sh 300"))
        self.assertTrue(bash("scripts/agent/attendi.sh 300 log; tail -5 log"))
        self.assertFalse(bash("tail -5 log"))
        self.assertTrue(uso.e_attesa("Monitor", {}))
        self.assertTrue(uso.e_attesa("TaskOutput", {}))

    def test_lavoro_vero(self):
        self.assertFalse(bash("cargo test -j 4"))
        self.assertFalse(bash("sleep 5 && cargo check"))
        self.assertFalse(bash(""))
        self.assertFalse(uso.e_attesa("Read", {}))


if __name__ == "__main__":
    unittest.main()

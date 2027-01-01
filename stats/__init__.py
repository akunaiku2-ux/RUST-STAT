"""Pure-Python statistical implementations mirroring the Rust `stat-methods-basics` crate.

The package is the Python twin of the Rust engine: every function implements the same
definitions as its Rust counterpart in ``rust-core/stat-methods-basics`` and is tested
against SciPy/statsmodels (see ``tests/stats/``).  Formulas and sources live in
``docs/literature/``.
"""

from . import methods_basics

__all__ = ["methods_basics"]

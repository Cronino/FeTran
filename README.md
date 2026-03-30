# FeTran

FeTran is a Rust-based data transfer package designed for Python projects.
It uses [PyO3](https://pyo3.rs/) and [maturin](https://github.com/PyO3/maturin) to build a native Python extension.

## Quick start

1. Create and activate a virtual environment:

```bash
python -m venv .venv
source .venv/bin/activate
```

2. Install build/test tools:

```bash
pip install -U pip maturin pytest
```

3. Build and install in editable mode:

```bash
maturin develop
```

4. Run tests:

```bash
pytest
```

## Example usage

```python
from fetran import transfer_summary

print(transfer_summary(3, 4096))
# Transferred 3 records (4096 bytes)
```

## Project layout

- `src/lib.rs`: Rust module exposed to Python.
- `python/fetran/__init__.py`: Python package entry point.
- `pyproject.toml`: Python packaging and maturin config.
- `Cargo.toml`: Rust crate config.

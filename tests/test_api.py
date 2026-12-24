from pathlib import Path

import foxidiz
import pytest


@pytest.fixture
def sample_tree(tmp_path: Path) -> Path:
    """Crée une arborescence temporaire pour les tests."""
    root = tmp_path

    (root / "root.txt").write_text("root")
    (root / "alpha").mkdir()
    (root / "alpha" / "first.py").write_text("print('first')")

    (root / "alpha" / "nested").mkdir()
    (root / "alpha" / "nested" / "second.py").write_text("print('second')")
    (root / "alpha" / "nested" / "data.txt").write_text("data")

    return root


def names(paths: list[str]) -> set[str]:
    """Récupère les noms des entrées trouvées."""
    return {Path(path).name for path in paths}


# ---------------------------------------------------------------------------
# find()
# ---------------------------------------------------------------------------

def test_find_files_and_directories(sample_tree: Path):
    results = foxidiz.find(str(sample_tree), "*")

    assert names(results) == {
        "root.txt",
        "alpha",
        "first.py",
        "nested",
        "second.py",
        "data.txt",
    }


def test_find_with_pattern(sample_tree: Path):
    results = foxidiz.find(str(sample_tree), "*.py")

    assert names(results) == {"first.py", "second.py"}


def test_find_non_recursive(sample_tree: Path):
    results = foxidiz.find(str(sample_tree), "*", recursive=False)

    assert names(results) == {"root.txt", "alpha"}


# ---------------------------------------------------------------------------
# find_files()
# ---------------------------------------------------------------------------

def test_find_files(sample_tree: Path):
    results = foxidiz.find_files(str(sample_tree))

    assert names(results) == {
        "root.txt",
        "first.py",
        "second.py",
        "data.txt",
    }


def test_find_files_with_pattern(sample_tree: Path):
    results = foxidiz.find_files(str(sample_tree), "*.py")

    assert names(results) == {"first.py", "second.py"}


def test_find_files_non_recursive(sample_tree: Path):
    results = foxidiz.find_files(
        str(sample_tree),
        "*",
        recursive=False,
    )

    assert names(results) == {"root.txt"}


# ---------------------------------------------------------------------------
# find_dirs()
# ---------------------------------------------------------------------------

def test_find_dirs(sample_tree: Path):
    results = foxidiz.find_dirs(str(sample_tree))

    assert names(results) == {"alpha", "nested"}


def test_find_dirs_with_pattern(sample_tree: Path):
    results = foxidiz.find_dirs(str(sample_tree), "n*")

    assert names(results) == {"nested"}


def test_find_dirs_non_recursive(sample_tree: Path):
    results = foxidiz.find_dirs(
        str(sample_tree),
        "*",
        recursive=False,
    )

    assert names(results) == {"alpha"}


# ---------------------------------------------------------------------------
# exists()
# ---------------------------------------------------------------------------

def test_exists_file(sample_tree: Path):
    assert foxidiz.exists(str(sample_tree / "root.txt")) is True


def test_exists_directory(sample_tree: Path):
    assert foxidiz.exists(str(sample_tree / "alpha")) is True


def test_exists_missing_path(sample_tree: Path):
    assert foxidiz.exists(str(sample_tree / "missing")) is False


# ---------------------------------------------------------------------------
# count()
# ---------------------------------------------------------------------------

def test_count_all_entries(sample_tree: Path):
    assert foxidiz.count(str(sample_tree)) == 6


def test_count_with_pattern(sample_tree: Path):
    assert foxidiz.count(str(sample_tree), "*.py") == 2


def test_count_non_recursive(sample_tree: Path):
    assert foxidiz.count(
        str(sample_tree),
        "*",
        recursive=False,
    ) == 2


# ---------------------------------------------------------------------------
# Errors
# ---------------------------------------------------------------------------

def test_invalid_pattern(sample_tree: Path):
    with pytest.raises(ValueError):
        foxidiz.find(str(sample_tree), "[")


def test_missing_search_directory(sample_tree: Path):
    missing = sample_tree / "does-not-exist"

    with pytest.raises(OSError):
        foxidiz.find(str(missing), "*")


def test_file_as_search_directory(sample_tree: Path):
    file_path = sample_tree / "root.txt"

    with pytest.raises(OSError):
        foxidiz.find(str(file_path), "*")

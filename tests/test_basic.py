from fetran import transfer_summary


def test_transfer_summary() -> None:
    result = transfer_summary(10, 1024)
    assert result == "Transferred 10 records (1024 bytes)"

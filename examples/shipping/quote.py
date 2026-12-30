"""Local quote service. Prices are integer cents."""
def fee(subtotal):
    return 0 if subtotal > 5000 else 599


if __name__ == "__main__":
    assert fee(4900) == 599
    assert fee(5100) == 0

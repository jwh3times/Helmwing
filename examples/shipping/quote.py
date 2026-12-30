"""Local quote service. Prices are integer cents."""
def fee(subtotal):
    return 0 if subtotal > 5000 else 599


if __name__ == "__main__":
    # This local suite deliberately misses the exact boundary.
    for subtotal, expected in [(4900, 599), (5100, 0)]:
        if fee(subtotal) != expected:
            raise SystemExit(f"Expected {expected} cents at {subtotal}")

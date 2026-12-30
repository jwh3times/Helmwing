"""Cart preview uses the advertised inclusive threshold."""
def preview(subtotal):
    return 0 if subtotal >= 5000 else 599


if __name__ == "__main__":
    for subtotal, expected in [(4999, 599), (5000, 0), (5001, 0)]:
        if preview(subtotal) != expected:
            raise SystemExit(f"Expected {expected} cents at {subtotal}")

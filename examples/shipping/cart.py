"""Cart preview uses the advertised inclusive threshold."""
def preview(subtotal):
    return 0 if subtotal >= 5000 else 599


if __name__ == "__main__":
    assert preview(5000) == 0
    assert preview(4999) == 599

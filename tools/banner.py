"""Build the README panorama and badges without rewriting game assets."""

from pathlib import Path

from art import Art, NEAREST, coupe, font, landscape, logo, palm

DOCS = Path(__file__).resolve().parents[1] / "docs"


def badges():
    sheet = font()
    for name, label, value, color in [
        ("version", "VER.", "0.1.0", "c51b42"),
        ("rust", "RUST", "2024", "b63b17"),
        ("platforms", "PC", "WINDOWS / LINUX", "853262"),
        ("languages", "IDIOMA", "ES / EN", "57348b"),
    ]:
        width = 6 * (len(label) + len(value)) + 18
        badge = Art(width, 15)
        badge.rect("211444", 0, 0, width - 1, 14)
        split = 6 * len(label) + 9
        badge.poly(color, split + 2, 0, width - 1, 0, width - 1, 14, split - 2, 14)
        for text, x in [(label, 5), (value, split + 5)]:
            for char in text:
                u, v = ord(char) % 32 * 6, ord(char) // 32 * 9
                badge.place(sheet.crop((u, v, u + 6, v + 9)), x, 3)
                x += 6
        badge.im.resize((width * 2, 30), NEAREST).save(DOCS / f"badge-{name}.png")


def main():
    scene = Art(480, 168)
    scene.place(landscape(104, 168), 0, 0)
    palm(scene, 469, 105, 113, -1)

    # Tail-light trails converge on the rear of the coupe.
    for x, y, end, color in [
        (0, 122, 106, "9a244d"),
        (56, 119, 106, "fa2449"),
        (149, 110, 107, "ff8556"),
        (0, 132, 110, "e31b46"),
        (30, 133, 111, "ff5437"),
        (97, 126, 112, "ff9849"),
        (0, 146, 116, "911f4a"),
        (117, 132, 115, "fa2449"),
    ]:
        scene.line(color, x, y, 216, end)
    scene.place(coupe().resize((360, 135), NEAREST), 184, 29)
    scene.place(logo(), 18, 16)

    output = DOCS / "banner.png"
    scene.im.convert("RGB").resize((1440, 504), NEAREST).save(output, optimize=True)
    badges()


if __name__ == "__main__":
    main()

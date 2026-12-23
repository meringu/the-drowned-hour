"""Makes every picture and map in the game from the sources in art/: python3 tools/art/make.py (under a minute).

Everything in assets/textures and assets/maps comes out of this, the same every time, so a picture is changed by
changing what draws it and running this again. It ends with the checks (qc.py, and the maps' own) and fails if one does.
"""
import build, font, maps, qc, scenes, title, walks


def main():
    build.main()
    walks.main()
    font.main()
    title.main()
    maps.main()
    scenes.main()
    qc.main()


if __name__ == "__main__":
    main()

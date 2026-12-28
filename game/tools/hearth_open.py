"""Open the native Hearth Library from a registered asset or state link."""

import ctypes
import re
import subprocess
import sys

import hearth_refs as refs


def target(uri):
    match = re.fullmatch(r'hearth-preview://open/([0-9a-f]{24})/?', uri)
    if not match:
        raise ValueError('This is not a valid Hearth preview link.')
    assets = refs.read(refs.C / 'Asset states.json')['assets']
    for key, item in assets.items():
        for state in ('', *(name.removeprefix('+') for name in item['states'])):
            if refs.preview(key, state).rsplit('/', 1)[-1] == match[1]:
                return key, state
    raise ValueError('This asset or state has changed. Open the latest Motion library in Obsidian.')


def open_library(key=None, state=''):
    game = refs.bridge.EXE.resolve()
    if not game.is_file():
        raise FileNotFoundError(f'Hearth.exe missing at {game}')
    return subprocess.Popen([str(game)], cwd=game.parent)


def open_link(uri):
    return open_library(*target(uri))


if __name__ == '__main__':
    try:
        if len(sys.argv) != 2:
            raise ValueError('Expected one Hearth link.')
        open_link(sys.argv[1])
    except Exception as exc:
        ctypes.windll.user32.MessageBoxW(None, str(exc)[:260], 'Hearth Library', 0x10)
        raise

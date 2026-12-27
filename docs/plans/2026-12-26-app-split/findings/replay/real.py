"""Count the shared pairs of the recorded edits against the files a checkout has.

Usage: python3 -I real.py <checkout> [--file <old file>]
"""
import argparse
import itertools
import json
import os
import re
import sys
from typing import NamedTuple

LIMIT = 80
SRC = 'crates/app/src/'
MOVED = 'crates/app-model/src/cards_model.rs'

# The eight old files, under SRC, and the names left out of each.
OLD = {
    'app': {'AppView', 'new', 'render'},
    'settings_view': {'SettingsView', 'new', 'render'},
    'terminal_area': {'TerminalArea', 'new', 'render'},
    'cards_panel': {'CardsPanel', 'new', 'render', 'handle'},
    'ticker': {'Ticker', 'new', 'render'},
    'sidebar': {'TicketsSidebar', 'new', 'render'},
    'phone/api': {'sections', 'post', 'get', 'handle'},
    'cards_model': set(),
}

# Files that already sat in those folders at c8ccd58: not new children.
EXISTING = {
    SRC + name + '.rs'
    for folder, names in (
        ('cards_panel', 'answer card copy evidence pr proposal result viewer'),
        ('settings_view', 'preview registry sections'),
        ('settings_view/sections',
         'accounts claude general ghosts layout notifications phone retro '
         'reviewer shortcuts status_bar terminal tickets tokens'),
        ('terminal_area',
         'browser cards closing files ghosts keymap launch poll restoring '
         'windows'),
    )
    for name in (folder + '/' + n for n in names.split())
}

DEFINITION = re.compile(
    r'(?:pub(?:\s*\([^)]*\))?\s+)?'
    r'(?:(?:default|const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*'
    r'(?:fn|struct|enum|mod|trait|const|static|type|impl)\b')

# `mod x;` only names a child file; the things in it are defined there.
DECLARATION = re.compile(r'(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+\w+\s*;')


class Result(NamedTuple):
    pairs: int
    unplaced: list  # (old file, name)
    doubled: list  # (old file, name, [child, ...])
    homes: dict  # old file -> {counted name: [file, ...]}; empty list: unplaced


def item_name(line):
    """The name of an item or definition line, else the whole line."""
    for pattern in (r'\b(?:fn|struct|enum|mod|trait)\s+(\w+)',
                    r'impl (?:[\w:<>]+ for )?(\w+)',
                    r'\b(?:const|static(?:\s+mut)?|type)\s+(\w+)'):
        found = re.search(pattern, line)
        if found:
            return found[1]
    return line


def defined(path):
    """The names a .rs file defines, at any depth."""
    with open(path, encoding='utf-8', errors='replace') as source:
        lines = (line.strip() for line in source)
        return {item_name(line) for line in lines
                if DEFINITION.match(line) and not DECLARATION.match(line)}


def definitions(checkout, key):
    """(parent path, its names, {child path: names}) of one old file."""
    parent = SRC + key + '.rs'
    if key == 'cards_model' and os.path.isfile(os.path.join(checkout, MOVED)):
        parent = MOVED
    full = os.path.join(checkout, parent)
    own = defined(full) if os.path.isfile(full) else set()
    children = {}
    for folder, _, files in os.walk(full[:-len('.rs')]):
        for name in files:
            path = os.path.join(folder, name)
            relative = os.path.relpath(path, checkout).replace(os.sep, '/')
            if name.endswith('.rs') and relative not in EXISTING:
                children[relative] = defined(path)
    return parent, own, dict(sorted(children.items()))


def replay(checkout, items):
    pairs, unplaced, doubled, homes = set(), [], [], {}
    for old, sessions in sorted(items.items()):
        key = old[len(SRC):-len('.rs')] if old.startswith(SRC) else None
        left_out = OLD.get(key, set())
        counted = {}  # session -> names
        for session, lines in sessions.items():
            names = {item_name(line) for line in lines if line} - left_out
            if names:
                counted[session] = names
        every = sorted(set().union(*counted.values()))
        if key in OLD:
            parent, own, children = definitions(checkout, key)
            homes[old] = {}
            for name in every:
                if name in own:
                    found = [parent]
                else:
                    found = [c for c, names in children.items() if name in names]
                homes[old][name] = found
                if not found:
                    unplaced.append((old, name))
                elif len(found) > 1:
                    doubled.append((old, name, found))
        else:
            homes[old] = {name: [old] for name in every}
        writers = {}  # file the edit counts in -> sessions
        for session, names in counted.items():
            for name in names:
                for path in homes[old][name] or [old]:
                    writers.setdefault(path, set()).add(session)
        for group in writers.values():
            pairs.update(itertools.combinations(sorted(group), 2))
    return Result(len(pairs), unplaced, doubled, homes)


def main(argv):
    parser = argparse.ArgumentParser(prog='real.py')
    parser.add_argument('checkout')
    parser.add_argument('--file', metavar='<old file>')
    args = parser.parse_args(argv)
    if not os.path.isdir(args.checkout):
        parser.error('no checkout at ' + args.checkout)
    here = os.path.dirname(os.path.abspath(__file__))
    data = os.path.join(here, '..', 'shared-items.json')
    try:
        with open(data, encoding='utf-8') as source:
            items = json.load(source)
    except (OSError, ValueError) as error:
        parser.error('cannot read shared-items.json (%s)' % type(error).__name__)
    if args.file is not None and args.file not in items:
        parser.error('no recorded edits for ' + args.file)
    result = replay(args.checkout, items)
    print('pairs', result.pairs)
    for old, name in result.unplaced:
        print('unplaced %s: %s' % (old, name))
    for old, name, children in result.doubled:
        print('doubled %s: %s: %s' % (old, name, ', '.join(children)))
    if args.file is not None:
        for name, found in result.homes[args.file].items():
            print('%s\t%s' % (name, ', '.join(found) or 'unplaced'))
    return 0 if result.pairs <= LIMIT else 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))

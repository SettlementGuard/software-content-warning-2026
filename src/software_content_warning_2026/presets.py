"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Monster List': 'Monster List for Content Warning.',
    'Map Markers': 'Preset Map Markers on the Content Warning page.',
    'Extract Timer': 'Preset Extract Timer on the Content Warning page.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# msxa-ed0b

"""Copy the files the mod shares with the Java line, then run the mod tool.

Nothing under assets/, icon.png or src/titles.rs is edited by hand:
  - title images come from the art library, trimmed and scaled by the Java repo's own
    make_titles.py, so both editions ship the same picture;
  - icon.png and the settings' texts exist only in the Java repo and are copied from there;
  - src/titles.rs is the table of the copied images and their sizes.

USAGE (from anywhere)
    py -3 tools/build.py              # copy, then build the .hmod and the local library
    py -3 tools/build.py run -- ...   # copy, then any other mod tool command
    py -3 tools/build.py --sync       # copy only
"""
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys

from PIL import Image

sys.dont_write_bytecode = True  # leave no __pycache__ in the Java repo

MOD = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JAVA = os.path.join(os.path.dirname(MOD), 'wanderingtraveler-monolith')
JAVA_ASSETS = os.path.join(JAVA, 'shared', 'resources', 'assets', 'wanderingtraveler')
IMAGES = os.path.join(MOD, 'assets', 'wanderingtraveler', 'textures', 'title')

# Vanilla titles for places the pinned game does not have yet.
NOT_YET = set()

# Titles of the mods whose Horizon port has the place, read out of each port's own package.
# The Java edition supports more. Mythic Upgrades' port has its biomes but does not generate them
# yet (0.2.0), so the README does not count them.
MODDED = [
    'eternal_starlight/starlight',
    'lostcities/lostcity',
    'mythicupgrades/cold_mythic_caves',
    'mythicupgrades/mythic_barrens',
    'mythicupgrades/mythic_rifts',
    'mythicupgrades/warm_mythic_caves',
    'the_bumblezone/the_bumblezone',
    'twilightforest/twilight_forest',
    'undergarden/undergarden',
]

# The Java settings screen's texts that this edition does not use, or says differently.
JAVA_TEXT = 'text.autoconfig.wanderingtraveler.'
UNUSED = {'show_tooltips', 'never_show_these_biomes'}
OWN_TEXT = {
    'wanderingtraveler.setting.plain_text_shadow_colour.tooltip': 'Only used when the setting above is off.',
}


def java_titles():
    """The Java repo's title generator: the art folder and the scaling rule live there."""
    path = os.path.join(JAVA, 'tools', 'make_titles.py')
    spec = importlib.util.spec_from_file_location('make_titles', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def write(path, data):
    """Write only a change, so an unchanged file does not trigger a rebuild."""
    if os.path.isfile(path):
        with open(path, 'rb') as f:
            if f.read() == data:
                return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'wb') as f:
        f.write(data)
    print('wrote', os.path.relpath(path, MOD))


def title_image(make, source):
    """The PNG as shipped. Kept by content, because optimising a PNG again takes seconds."""
    with open(source, 'rb') as f, open(make.__file__, 'rb') as rules:
        name = hashlib.sha256(f.read() + rules.read()).hexdigest() + '.png'
    kept = os.path.join(MOD, 'target', 'titles', name)
    if not os.path.isfile(kept):
        image, _ = make.scaled(make.trim(Image.open(source).convert('RGBA')))
        os.makedirs(os.path.dirname(kept), exist_ok=True)
        image.save(kept + '.part', 'PNG', optimize=True)
        os.replace(kept + '.part', kept)
    with open(kept, 'rb') as f:
        return f.read()


def language():
    """The settings' names, from the Java edition's language file, under this edition's keys."""
    with open(os.path.join(JAVA_ASSETS, 'lang', 'en_us.json'), encoding='utf-8') as f:
        java = json.load(f)
    texts = {}
    for key, text in java.items():
        if not key.startswith(JAVA_TEXT):
            texts[key] = text
            continue
        kind, _, rest = key[len(JAVA_TEXT):].partition('.')
        name, _, tooltip = rest.partition('.')
        name = re.sub('([A-Z])', r'_\1', name).lower()
        if kind == 'category':
            texts['wanderingtraveler.category.' + name] = text
        elif kind == 'option' and name not in UNUSED:
            ours = 'wanderingtraveler.setting.' + name + ('.tooltip' if tooltip else '')
            # Java writes a tooltip as several lines; here it is one text, wrapped by the page.
            texts[ours] = texts[ours] + ' ' + text if ours in texts else text
    texts.update(OWN_TEXT)
    return json.dumps(texts, ensure_ascii=False, indent=2) + '\n'


def sync():
    make = java_titles()
    rows, keep = [], set()
    # Vanilla titles sit at the top of the art folder, another mod's in a folder of its own.
    names = {f[:-4] for f in os.listdir(make.TITLES) if f.endswith('.png')} - NOT_YET
    for key in sorted(['minecraft/' + name for name in names] + MODDED):
        ns, name = key.split('/')
        source = os.path.join(make.TITLES, '' if ns == 'minecraft' else ns, name + '.png')
        target = os.path.join(IMAGES, ns, name + '.png')
        write(target, title_image(make, source))
        with Image.open(target) as image:
            size = image.size
        keep.add(os.path.normcase(target))
        rows.append('    Title {\n        id: "%s:%s",\n        texture: "wanderingtraveler:textures/title/%s.png",\n'
                    '        width: %d,\n        height: %d,\n    },\n' % (ns, name, key, *size))
    for folder, _, files in os.walk(IMAGES):
        for f in files:
            path = os.path.join(folder, f)
            if os.path.normcase(path) not in keep:
                os.remove(path)
                print('removed', os.path.relpath(path, MOD))
    write(os.path.join(MOD, 'src', 'titles.rs'),
          ('//! Written by tools/build.py from the title images. Do not edit.\nuse crate::Title;\n\n'
           '#[rustfmt::skip]\npub const TITLES: &[Title] = &[\n%s];\n' % ''.join(rows)).encode())
    write(os.path.join(MOD, 'assets', 'wanderingtraveler', 'lang', 'en_us.json'), language().encode())
    with open(os.path.join(JAVA_ASSETS, 'icon.png'), 'rb') as f:
        write(os.path.join(MOD, 'icon.png'), f.read())


def mod_tool():
    """`cargo horizon-mod` when installed, else the one built in the Horizon clone."""
    if shutil.which('cargo-horizon-mod'):
        return ['cargo', 'horizon-mod']
    exe = 'cargo-horizon-mod' + ('.exe' if os.name == 'nt' else '')
    built = os.path.join(os.path.dirname(os.path.dirname(MOD)), 'Horizon', 'target', 'release', exe)
    if os.path.isfile(built):
        return [built, 'horizon-mod']
    raise SystemExit('no mod tool: run `cargo build --release --locked -p cargo-horizon-mod` in the Horizon clone')


def tool_env(tool):
    """On Windows the SDK is built with the gnu toolchain, so use the Horizon launcher's own copy:
    it brings the MinGW programs a rustup toolchain lacks."""
    env = dict(os.environ)
    if os.name != 'nt' or env.get('HORIZON_RUSTC'):
        return env
    index = os.path.join(MOD, '.horizon', 'sdk', 'sdk.json')
    if not os.path.isfile(index):
        # Fetch the pinned SDK first: it names its Rust. `check` prepares it on a fresh checkout.
        subprocess.call(tool + ['check'], cwd=MOD, stdout=subprocess.DEVNULL)
    with open(index, encoding='utf-8') as f:
        name = json.load(f)['toolchain']['rust'] + '-x86_64-pc-windows-gnu'
    rust = os.path.join(env['APPDATA'], 'horizon-launcher', 'rust', name)
    if not os.path.isdir(rust):
        raise SystemExit('no Rust %s: run `horizon-launcher rust install` first' % name)
    env['HORIZON_RUSTC'] = os.path.join(rust, 'bin', 'rustc.exe')
    env['CARGO'] = os.path.join(rust, 'bin', 'cargo.exe')
    env['PATH'] = os.path.join(rust, 'mingw64', 'bin') + os.pathsep + env['PATH']
    return env


if __name__ == '__main__':
    args = sys.argv[1:]
    sync()
    if args != ['--sync']:
        tool = mod_tool()
        sys.exit(subprocess.call(tool + (args or ['build']), cwd=MOD, env=tool_env(tool)))

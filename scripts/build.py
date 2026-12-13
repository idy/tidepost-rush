import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

if sys.version_info < (3, 11):
    sys.exit("Set PYTHON to a Python 3.11+ interpreter.")

import tomllib

GAME = "tidepost-rush"
DEVICE = "aarch64-unknown-linux-gnu"
WEB = "wasm32-unknown-emscripten"
TARGETS = {DEVICE: ("lite", f"bin/{GAME}"), WEB: ("full", "index.html")}
DIST = Path(os.environ.get("DIST_DIR", "dist")).absolute()


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def metadata(target):
    features = ["--features", "gizlet-os"] if target == DEVICE else []
    return json.loads(output("cargo", "metadata", "--locked", "--format-version=1",
                             "--filter-platform", target, *features))


def crate_root(info, name):
    for crate in info["packages"]:
        if crate["name"] == name:
            return Path(crate["manifest_path"]).parent
    sys.exit(f"Missing Cargo dependency {name}")


def notices(info):
    files = {"LICENSE": Path("LICENSE"), "ASSETS.md": Path("ASSETS.md")}
    files["licenses/raylib.txt"] = crate_root(info, "raylib-sys") / "raylib/LICENSE"
    files["licenses/gizlet-device-input.txt"] = crate_root(info, "gizlet-device-input") / "LICENSE"
    graph = {node["id"]: node["deps"] for node in info["resolve"]["nodes"]}
    linked = set()
    pending = [info["resolve"]["root"]]
    while pending:
        current = pending.pop()
        for dep in graph[current]:
            if dep["pkg"] not in linked and any(edge["kind"] is None for edge in dep["dep_kinds"]):
                linked.add(dep["pkg"])
                pending.append(dep["pkg"])
    for crate in info["packages"]:
        license_path = Path(crate["manifest_path"]).parent / "LICENSE-MIT"
        if crate["id"] in linked and license_path.is_file():
            files[f"licenses/{crate['name']}-{crate['version']}.txt"] = license_path
    return files


def runtime_assets():
    files = {}
    root = Path("assets")
    if root.is_symlink():
        sys.exit("assets must be a project directory")
    for path in sorted(root.rglob("*")):
        if any(part.startswith(".") for part in path.parts):
            continue
        if path.is_symlink() or any(char in str(path) for char in "\r\n\\"):
            sys.exit(f"Unsafe asset path: {path}")
        if path.is_file():
            files[path.as_posix()] = path
    if not files:
        print("Warning: no runtime assets, packaging the code-only build.", file=sys.stderr)
    return files


def check_elf(path):
    data = path.read_bytes()
    if (data[:6] != b"\x7fELF\x02\x01" or data[18:20] != b"\xb7\x00"
            or b"libraylib.so.600\0" not in data):
        sys.exit(f"{path} must be ARM64 ELF with Gizlet Runtime 1 raylib 6.0 (libraylib.so.600)")


def handheld(release):
    library = Path(os.environ.get("GIZLET_RAYLIB_LIB", "")).absolute()
    if not (library / "libraylib.so").is_file():
        sys.exit("Set GIZLET_RAYLIB_LIB to the Gizlet Runtime 1 directory containing libraylib.so.")
    check_elf(library / "libraylib.so")
    match = re.search(r'\.?lib_dir"?\s*[:=]\s*"([^"]+)"', output("zig", "env"))
    if not match:
        sys.exit("Could not locate the Zig libc headers. Use Zig 0.17.1.")
    include = Path(match[1]) / "libc/include"
    headers = ("aarch64-linux-gnu", "generic-glibc", "any-linux-any")
    compiler = str(Path("scripts/zig-cc").absolute())
    env = dict(os.environ, GIZLET_RAYLIB_LIB=str(library),
               CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=compiler,
               CC_aarch64_unknown_linux_gnu=compiler,
               AR_aarch64_unknown_linux_gnu="zig ar",
               BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu=" ".join(
                   f"-isystem {shlex.quote(str(include / folder))}" for folder in headers))
    subprocess.run(["cargo", "build", "--release", "--locked", "--bin", GAME,
                    "--target", DEVICE, "--features", "gizlet-os"], env=env, check=True)
    check_elf(release / GAME)
    return release / GAME


def build_web(info, release, assets, folder):
    if not shutil.which("emcc"):
        sys.exit("Activate Emscripten with 'source /path/to/emsdk/emsdk_env.sh' before building web.")
    emscripten = Path(output("em-config", "EMSCRIPTEN_ROOT"))
    sysroot = Path(output("em-config", "CACHE")) / "sysroot"
    env = dict(os.environ, EMCC_CFLAGS="-sUSE_GLFW=3",
               BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten=shlex.quote(f"--sysroot={sysroot}"))
    bridge = Path("web/bridge.js").absolute()
    sdk = crate_root(info, "gizlet-device-input") / "web/src/emscripten.js"
    revision = hashlib.sha256(bridge.read_bytes() + sdk.read_bytes()).hexdigest()
    flags = ["--js-library", bridge, "--js-library", sdk, "-sUSE_GLFW=3",
             "-sGL_ENABLE_GET_PROC_ADDRESS=1", "-sMIN_WEBGL_VERSION=2", "-sMAX_WEBGL_VERSION=2",
             "-sSTACK_SIZE=8388608", "-sALLOW_MEMORY_GROWTH=1", "-sFORCE_FILESYSTEM=1",
             "-sENVIRONMENT=web"]
    subprocess.run(["cargo", "rustc", "--release", "--locked", "--target", WEB,
                    "--bin", GAME, "--", f'--cfg=tidepost_bridge="{revision}"',
                    *(f"-Clink-arg={flag}" for flag in flags)], env=env, check=True)
    folder.mkdir()
    files = notices(info)
    files["licenses/emscripten.txt"] = emscripten / "LICENSE"
    for name, source in assets.items():
        if source.suffix.lower() in (".txt", ".md") or source.name.startswith("LICENSE"):
            files[name] = source
    for name in ("index.html", "case.css", "player.js"):
        files[name] = Path("web") / name
    files[f"{GAME}.js"] = release / f"{GAME}.js"
    files[f"{GAME}.wasm"] = release / (GAME.replace("-", "_") + ".wasm")
    for name, source in files.items():
        destination = folder / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    if assets:
        paths = [f"{str(path.absolute()).replace('@', '@@')}@/{name.replace('@', '@@')}"
                 for name, path in assets.items()]
        subprocess.run([sys.executable, emscripten / "tools/file_packager.py", "assets.data",
                        "--preload", *paths, "--js-output=preload.js", "--no-node", "--quiet"],
                       cwd=folder, check=True)
    else:
        (folder / "preload.js").touch()


def manifest_for(spec, target):
    tier, entry = TARGETS[target]
    package = next((item for item in spec["packages"] if item["target"] == target
                    and item["tier"] == tier), None)
    if not package or package.get("entry") != entry:
        sys.exit(f"Expected {target} {tier} with entry {entry} in gizlet.toml")
    if spec.get("kind", "app") != "app" or spec.get("runtime", 1) != 1:
        sys.exit("Tidepost Rush requires a Runtime 1 app manifest")
    if not re.fullmatch(r"[a-z0-9.-]+", spec["id"]) or not re.fullmatch(
            r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?", spec["version"]):
        sys.exit("Invalid id or version in gizlet.toml")
    keys = ("id", "version", "name", "names", "description", "descriptions", "color",
            "platform", "background")
    return {"schema": 3, "kind": "app", "runtime": 1,
            **{key: spec[key] for key in keys if key in spec}, **package}


def pack(folder, spec, manifest, files):
    if "icon" in spec:
        icon = Path(spec["icon"])
        if not icon.resolve().is_relative_to(Path.cwd()) or icon.is_symlink():
            sys.exit(f"Invalid project icon path: {icon}")
        if icon.is_file():
            manifest["icon"] = "icon" + icon.suffix.lower()
            files[manifest["icon"]] = icon
        else:
            print(f"Warning: {icon} is missing, omitting the icon.", file=sys.stderr)
    output_name = "{id}-{version}-{target}-{tier}.gzl".format(**manifest)
    archive = folder / output_name
    files["manifest.json"] = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
    checksums = []
    with ZipFile(archive, "w") as package:
        for name in [*sorted(files), "CHECKSUMS"]:
            content = files[name] if name != "CHECKSUMS" else "".join(checksums).encode()
            data = content.read_bytes() if isinstance(content, Path) else content
            mode = 0o755 if name.startswith("bin/") else 0o644
            item = ZipInfo(name)
            item.create_system = 3
            item.external_attr = (0o100000 | mode) << 16
            package.writestr(item, data, compress_type=ZIP_DEFLATED)
            if name != "CHECKSUMS":
                checksums.append(f"{hashlib.sha256(data).hexdigest()}  {name}\n")
    archive.replace(DIST / output_name)
    print(DIST / output_name, flush=True)


def main():
    parser = argparse.ArgumentParser(prog="./scripts/dev.sh")
    parser.add_argument("mode", choices=("web", "test-web", "package"))
    parser.add_argument("--serve", action="store_true")
    parser.add_argument("targets", nargs="*")
    args = parser.parse_args()
    if args.serve and args.mode != "test-web":
        parser.error("--serve is available with test-web")
    if args.mode != "package" and args.targets:
        parser.error(f"{args.mode} takes no targets")
    if args.mode == "test-web":
        if not (DIST / "web/index.html").is_file():
            sys.exit("Build the browser game first with ./scripts/dev.sh web")
        sdk = os.environ.get("GIZLET_INPUT_SDK") or crate_root(metadata(WEB), "gizlet-device-input") / "web/src"
        options = ["--serve"] if args.serve else []
        os.execlp("node", "node", "web/playtest.mjs", str(DIST / "web"), str(sdk), *options)
    targets = dict.fromkeys(args.targets or [DEVICE if args.mode == "package" else WEB])
    for target in targets:
        if target not in TARGETS:
            parser.error(f"Unsupported target {target}. Choose {DEVICE} or {WEB}.")
    spec = tomllib.loads(Path("gizlet.toml").read_text(encoding="utf-8"))
    assets = runtime_assets()
    if WEB in targets and (DIST / "web").exists() and not (DIST / f"web/{GAME}.js").is_file():
        if not (DIST / "web").is_dir() or any((DIST / "web").iterdir()):
            sys.exit(f"Refusing to replace unrelated directory: {DIST / 'web'}")
    DIST.mkdir(parents=True, exist_ok=True)
    for target in targets:
        manifest = manifest_for(spec, target)
        info = metadata(target)
        release = Path(info["target_directory"]) / target / "release"
        with tempfile.TemporaryDirectory(dir=DIST, prefix=".tidepost-") as staging:
            folder = Path(staging)
            if target == WEB:
                page = folder / "web"
                build_web(info, release, assets, page)
                if (DIST / "web").exists():
                    (DIST / "web").rename(folder / "previous")
                page.rename(DIST / "web")
                print(DIST / "web/index.html", flush=True)
                files = {path.relative_to(DIST / "web").as_posix(): path
                         for path in (DIST / "web").rglob("*") if path.is_file()}
            else:
                files = {manifest["entry"]: handheld(release), **assets, **notices(info)}
            if args.mode == "package":
                pack(folder, spec, manifest, files)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"Tidepost build failed: {error}")

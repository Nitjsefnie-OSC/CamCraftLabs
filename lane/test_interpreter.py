# Lane archive and isolation checks based on Python tarfile and Docker CLI contracts.
import importlib.util
import io
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location('extractor', HERE / 'extract-interpreter.py')
extractor = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(extractor)


def archive(entries):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode='w') as output:
        for name, kind in entries:
            member = tarfile.TarInfo(name)
            member.type = kind
            member.linkname = 'elsewhere' if kind != tarfile.REGTYPE else ''
            member.size = 2 if kind == tarfile.REGTYPE else 0
            output.addfile(member, io.BytesIO(b'ok'))
    data.seek(0)
    return data


class OutputTests(unittest.TestCase):
    def run_extract(self, entries, kind='rs274'):
        with tempfile.TemporaryDirectory() as out:
            extractor.extract(archive(entries), kind, ['parts/a.nc'], out)
            self.assertEqual((Path(out) / 'parts/a.nc.canon').read_bytes(), b'ok')

    def test_expected_files(self):
        self.run_extract([('parts/a.nc.canon', tarfile.REGTYPE),
                          ('rs274-version.txt', tarfile.REGTYPE)])

    def test_refuses_unrequested_names_and_links(self):
        for name, kind in [('../escape', tarfile.REGTYPE), ('/escape', tarfile.REGTYPE),
                           ('other.canon', tarfile.REGTYPE),
                           ('parts/a.nc.canon', tarfile.SYMTYPE),
                           ('parts/a.nc.canon', tarfile.LNKTYPE),
                           ('parts/a.nc.canon', tarfile.FIFOTYPE)]:
            with self.subTest(name=name, kind=kind), self.assertRaises(ValueError):
                self.run_extract([(name, kind)])

    def test_missing_and_duplicate(self):
        for entries in [[], [('parts/a.nc.canon', tarfile.REGTYPE)] * 2]:
            with self.assertRaises(ValueError):
                self.run_extract(entries)

    def test_existing_parent_link(self):
        with tempfile.TemporaryDirectory() as out, tempfile.TemporaryDirectory() as other:
            (Path(out) / 'parts').symlink_to(other)
            with self.assertRaises(ValueError):
                extractor.extract(archive([('parts/a.nc.canon', tarfile.REGTYPE)]),
                                  'rs274', ['parts/a.nc'], out)
            self.assertEqual(list(Path(other).iterdir()), [])

    def test_existing_file_link(self):
        with tempfile.TemporaryDirectory() as out, tempfile.TemporaryDirectory() as other:
            (Path(out) / 'parts').mkdir()
            victim = Path(other) / 'victim'
            victim.write_text('original')
            (Path(out) / 'parts/a.nc.canon').symlink_to(victim)
            with self.assertRaises(FileExistsError):
                extractor.extract(archive([('parts/a.nc.canon', tarfile.REGTYPE)]),
                                  'rs274', ['parts/a.nc'], out)
            self.assertEqual(victim.read_text(), 'original')

    def test_grbl_optional_timeout(self):
        with tempfile.TemporaryDirectory() as out:
            entries = [(f'./parts/a.nc.{suffix}', tarfile.REGTYPE)
                       for suffix in ['resp', 'blocks', 'pos', 'timeout']]
            extractor.extract(archive(entries), 'grbl', ['parts/a.nc'], out)
            self.assertEqual(len(list((Path(out) / 'parts').iterdir())), 4)

    def test_grbl_response_or_timeout_required_per_program(self):
        for suffixes, accepted in [(['blocks', 'resp'], True),
                                   (['blocks', 'timeout'], True),
                                   (['blocks'], False),
                                   (['timeout'], False)]:
            with self.subTest(suffixes=suffixes), tempfile.TemporaryDirectory() as out:
                entries = [(f'parts/a.nc.{suffix}', tarfile.REGTYPE)
                           for suffix in suffixes]
                if accepted:
                    extractor.extract(archive(entries), 'grbl', ['parts/a.nc'], out)
                else:
                    with self.assertRaises(ValueError):
                        extractor.extract(archive(entries), 'grbl', ['parts/a.nc'], out)

    def test_grbl_timeout_cannot_cover_another_program(self):
        with tempfile.TemporaryDirectory() as out:
            entries = [(name, tarfile.REGTYPE) for name in
                       ['a.nc.blocks', 'a.nc.timeout', 'b.nc.blocks']]
            with self.assertRaises(ValueError):
                extractor.extract(archive(entries), 'grbl', ['a.nc', 'b.nc'], out)

    def test_setup_and_run_are_separate(self):
        for kind in ['rs274', 'grbl']:
            script = '''
set -eu
name=test
here="$1"
on_host() { printf '%s\\n' "$1"; }
. "$here/interpreter-container.sh"
setup_interpreter "$2"
cleanup_interpreter
'''
            result = subprocess.run(['sh', '-c', script, 'test', str(HERE), kind],
                                    capture_output=True, text=True, check=True)
            lines = result.stdout.splitlines()
            runtime = next(line for line in lines if '--network none' in line)
            self.assertIn('--cap-drop ALL', runtime)
            self.assertIn('--user 65534:65534', runtime)
            self.assertIn('--security-opt no-new-privileges', runtime)
            self.assertLess(result.stdout.index('docker commit'),
                            result.stdout.index('--network none'))
            self.assertIn('docker image rm test-image', result.stdout)
            self.assertIn('20250815T000000Z', result.stdout)
            self.assertIn('=1:2.9.4-2' if kind == 'rs274' else 'gcc=4:14.2.0-1',
                          (result.stdout + result.stderr))

    def test_a_named_image_is_built_once_and_each_run_has_its_own_container(self):
        script = '''
set -eu
here="$1"
built=no
on_host() {
  case $1 in
    'docker image inspect'*) [ $built = yes ]; return ;;
    'docker commit'*) built=yes ;;
  esac
  printf '%s\\n' "$1"
}
. "$here/interpreter-container.sh"
for name in one two; do setup_interpreter rs274; cleanup_interpreter; done
'''
        lines = subprocess.run(['sh', '-c', script, 'test', str(HERE)], capture_output=True, text=True, check=True,
                               env={**os.environ, 'INTERPRETER_IMAGE': 'shared'}).stdout.splitlines()
        self.assertEqual([line for line in lines if 'docker commit' in line],
                         ['docker commit one-build shared-rs274 >/dev/null'])
        runs = [line for line in lines if '--network none' in line]
        self.assertEqual(len(runs), 2)
        for name, line in zip(('one', 'two'), runs):
            self.assertIn(f'--name {name} ', line)
            self.assertIn('--cap-drop ALL --security-opt no-new-privileges --user 65534:65534', line)
            self.assertIn(' shared-rs274 sleep', line)
            self.assertTrue(any(f'docker rm -f {name} ' in x for x in lines))
        self.assertFalse(any('image rm' in line for line in lines))


if __name__ == '__main__':
    unittest.main()

# Test-only: lets the launch extra reach every dev command, and their answers reach logcat.
def sub(path, old, new):
    s = open(path).read()
    assert old in s, (path, old)
    open(path, "w").write(s.replace(old, new))

p = "src/crates/vector-app/src/devctl.rs"
sub(p, 'eprintln!("[devctl]', 'log::info!("[devctl]')
sub("src/crates/vector-app/src/ui_perf.rs", '"wait" => return,\n                _ => {}', '"wait" => return,\n                _ => crate::devctl::run(self, &step, window, cx),')

# A desktop-only step, which this feature leaves dangling on Android.
s = open(p).read().splitlines(True)
open(p, "w").write("".join(l for l in s if "app.dev_phone_overlay(" not in l))

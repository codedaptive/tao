use super::wrapper_script::wrapper_script;

#[test]
fn wrapper_script_times_the_real_program_and_appends_its_interval() {
    for ((perl, real, log, program), shebang, assignment, append, interval) in [
        (
            ("/usr/bin", "/opt/x/ruff", "/tmp/e.log", "ruff"),
            "#!/usr/bin/perl\n",
            "my $real = '/opt/x/ruff';",
            "open(my $log, '>>', '/tmp/e.log')",
            "'ruff', $start, $end",
        ),
        (
            ("/opt/perl/bin", "/usr/bin/true", "/t/control.log", "true"),
            "#!/opt/perl/bin/perl\n",
            "my $real = '/usr/bin/true';",
            "open(my $log, '>>', '/t/control.log')",
            "'true', $start, $end",
        ),
    ] {
        let script = wrapper_script(perl, real, log, program);
        assert!(script.starts_with(shebang), "{program}: expected {shebang}");
        for fragment in [assignment, append, interval] {
            assert!(script.contains(fragment), "{program}: missing {fragment}");
        }
        let system = script.find("system {").unwrap();
        assert!(script.find("my $start = time;").unwrap() < system, "{program}");
        assert!(system < script.find("my $end = time;").unwrap(), "{program}");
    }
}

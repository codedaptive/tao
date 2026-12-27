pub fn wrapper_script(perl: &str, real: &str, log: &str, program: &str) -> String {
    format!(r#"#!{perl}/perl
use strict;
use warnings;
use Time::HiRes qw(time);
my $real = '{real}';
my $start = time;
my $status = system {{ $real }} $real, @ARGV;
my $end = time;
open(my $log, '>>', '{log}') or die "cannot open the engine log: $!";
printf $log "%s\t%.6f\t%.6f\n", '{program}', $start, $end;
close($log);
exit 127 if $status == -1;
if ($status & 127) {{ kill($status & 127, $$); exit(128 + ($status & 127)); }}
exit($status >> 8);
"#)
}

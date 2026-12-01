#!/usr/bin/env nu

def main [day: int, part: int = 1] {
    let day = ($day | into string | fill --alignment right --character '0' --width 2)
    let dir = (jj root | path join days $day)

    let run = {||
        clear
        try {
            cargo run --quiet -p $"day-($day)" --bin $"part($part)"
        } catch {
            print $"(ansi red)-- fehlgeschlagen --(ansi reset)"
        }
    }

    do $run
    for _ in (watch $dir --quiet --debounce 200ms) {
        do $run
    }
}

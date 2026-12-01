#!/usr/bin/env nu

def main [day: int] {
  let root = (jj root)
  let day = ($day | into string | fill --alignment right --character  '0' --width 2)
  let dir = ($root | path join days $day)

  if ($dir | path exists) {
    error make {msg: $"(dir) already exists"}
  }

  mkdir ($root | path join days)
  cp -r ($root | path join template) $dir

  for file in [Cargo.toml, "src/bin/part1.rs", "src/bin/part2.rs"] {
    let path = $dir | path join $file
    open --raw $path | str replace --all '@DAY@' $day | save $path --force
  }

  touch ($dir | path join input.txt)
  print $"crated ($day)"
}

// The names of a track's layouts, short enough for a thumbnail: most authors
// repeat the track's name in each ("Nurburgring - 1967 - Betonschleife"), and
// cut at the thumbnail's width they all read the same. What they all begin
// with is dropped; a name that is nothing else keeps it.
export function shortLayoutNames(names: string[]): string[] {
  const words = names.map((n) => n.trim().split(/\s+/));
  let shared = 0;
  while (names.length > 1 && words[0][shared] && words.every((w) => w[shared] === words[0][shared])) shared++;
  return names.map((name, i) => {
    const rest = words[i].slice(shared).join(" ").replace(/^[-–—:,|/\s]+/, "");
    return rest || name.trim();
  });
}

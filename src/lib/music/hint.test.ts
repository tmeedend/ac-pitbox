import { describe, expect, it } from "vitest";
import { hintTitle, safeLink, searchLinks, searchQuery, steamMatch, type MusicHint } from "./hint";

const hint = (over: Partial<MusicHint>): MusicHint => ({
  kind: "file",
  name: "03 moon",
  title: null,
  artist: null,
  album: null,
  tracks: null,
  steam: null,
  link: null,
  ...over,
});

describe("a music hint (§16.10)", () => {
  it("names a track by its tags, a folder by its album, else by its name", () => {
    expect(hintTitle(hint({ title: "Moon Over the Castle", artist: "Masahiro Ando" }))).toBe(
      "Moon Over the Castle — Masahiro Ando",
    );
    expect(hintTitle(hint({}))).toBe("03 moon");
    expect(hintTitle(hint({ kind: "folder", name: "Mood", album: "Some OST" }))).toBe("Some OST");
    expect(searchQuery(hint({ steam: "A Game Soundtrack" }))).toBe("A Game Soundtrack soundtrack");
  });

  it("searches the music services with the music's words", () => {
    const links = searchLinks(hint({ title: "Moon", artist: "Ando" }));
    expect(links.map((l) => l.service)).toEqual(["youtube", "youtube_music", "spotify", "web"]);
    expect(links[0].url).toBe("https://www.youtube.com/results?search_query=Moon%20Ando");
    expect(links[2].url).toBe("https://open.spotify.com/search/Moon%20Ando");
  });

  // A shared file comes from someone else: only an https page, shown by its site.
  it("opens only https links, shown by their site", () => {
    expect(safeLink("https://www.youtube.com/watch?v=1")?.host).toBe("youtube.com");
    expect(safeLink("http://example.com")).toBeNull();
    expect(safeLink("javascript:alert(1)")).toBeNull();
    expect(safeLink("file:///C:/x.exe")).toBeNull();
    expect(safeLink(null)).toBeNull();
  });

  it("matches a Steam soundtrack of this machine by its store name", () => {
    const here = [{ name: "A Game Soundtrack", path: "x" }];
    expect(steamMatch(hint({ steam: "a game soundtrack " }), here)?.path).toBe("x");
    expect(steamMatch(hint({}), here)).toBeUndefined();
  });
});

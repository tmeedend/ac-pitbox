import { describe, expect, it } from "vitest";
import { formatTime, isYoutube, parseTime, parseYoutube, youtubeAddress } from "./youtube";

describe("a YouTube address as a music source (§16.11)", () => {
  it("is told from a path by its scheme and host", () => {
    expect(isYoutube("https://www.youtube.com/watch?v=abcdef")).toBe(true);
    expect(isYoutube("https://youtu.be/abcdef")).toBe(true);
    expect(isYoutube("C:\\Music\\Menu")).toBe(false);
    expect(isYoutube("http://www.youtube.com/watch?v=abcdef")).toBe(false);
    expect(isYoutube("https://www.youtube.com.evil.example/watch?v=abcdef")).toBe(false);
    expect(isYoutube(null)).toBe(false);
  });

  it("reads every form one copies from a browser", () => {
    expect(parseYoutube("https://www.youtube.com/watch?v=RFi98VZETm0&list=RDRFi98VZETm0")).toMatchObject({
      video: "RFi98VZETm0",
      list: "RDRFi98VZETm0",
    });
    expect(parseYoutube("https://youtu.be/RFi98VZETm0?t=754")).toMatchObject({ video: "RFi98VZETm0", start: 754 });
    expect(parseYoutube("https://www.youtube.com/shorts/RFi98VZETm0")?.video).toBe("RFi98VZETm0");
    expect(parseYoutube("https://www.youtube.com/playlist?list=PLabcdef")).toMatchObject({
      video: null,
      list: "PLabcdef",
    });
    expect(parseYoutube("https://www.youtube.com/watch?t=12m34s&v=RFi98VZETm0")?.start).toBe(754);
  });

  it("names nothing playable: no source", () => {
    expect(parseYoutube("https://www.youtube.com/")).toBeNull();
    expect(parseYoutube("https://www.youtube.com/watch?v=<script>")).toBeNull();
    expect(parseYoutube("https://vimeo.com/123456")).toBeNull();
  });

  it("keeps an end only after its start", () => {
    const part = parseYoutube("https://www.youtube.com/watch?v=RFi98VZETm0&t=600&end=900");
    expect(part).toMatchObject({ start: 600, end: 900 });
    expect(parseYoutube("https://www.youtube.com/watch?v=RFi98VZETm0&t=900&end=600")?.end).toBeNull();
  });

  it("stores one form whatever was pasted, and reads it back", () => {
    const pasted = "https://youtu.be/RFi98VZETm0?si=tracking&t=600";
    const stored = youtubeAddress({ ...parseYoutube(pasted)!, end: 900 });
    expect(stored).toBe("https://www.youtube.com/watch?v=RFi98VZETm0&t=600&end=900");
    expect(parseYoutube(stored)).toEqual({ video: "RFi98VZETm0", list: null, start: 600, end: 900 });
    expect(youtubeAddress({ video: null, list: "PLabcdef", start: null, end: null })).toBe(
      "https://www.youtube.com/playlist?list=PLabcdef",
    );
  });

  it("reads and writes times as people type them", () => {
    expect(parseTime("754")).toBe(754);
    expect(parseTime("754s")).toBe(754);
    expect(parseTime("12m34s")).toBe(754);
    expect(parseTime("1h2m3s")).toBe(3723);
    expect(parseTime("12:34")).toBe(754);
    expect(parseTime("1:02:03")).toBe(3723);
    expect(parseTime("12:75")).toBeNull();
    expect(parseTime("abc")).toBeNull();
    expect(parseTime("")).toBeNull();
    expect(formatTime(754)).toBe("12:34");
    expect(formatTime(3723)).toBe("1:02:03");
  });
});

import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";

import { StubNode, comment } from "./dom-stub.mjs";

const require = createRequire(import.meta.url);
const { sanitize, normalizeUrl, validatePort, buildBody, noticeOf } =
  require("../lib/extract.js");

function root(children = []) {
  return new StubNode("html", {}, children);
}

test("si_sanitize_removes_script", () => {
  const result = sanitize(root([new StubNode("script"), new StubNode("p")]));
  assert.equal(result.deleted.script, 1);
  assert.ok(!result.html.includes("<script"));
});

test("si_sanitize_removes_style", () => {
  const result = sanitize(root([new StubNode("style")]));
  assert.equal(result.deleted.style, 1);
  assert.ok(!result.html.includes("<style"));
});

test("si_sanitize_removes_noscript", () => {
  const result = sanitize(root([new StubNode("noscript")]));
  assert.equal(result.deleted.noscript, 1);
  assert.ok(!result.html.includes("<noscript"));
});

test("si_sanitize_removes_template", () => {
  const result = sanitize(root([new StubNode("template")]));
  assert.equal(result.deleted.template, 1);
  assert.ok(!result.html.includes("<template"));
});

test("si_sanitize_removes_comment", () => {
  const result = sanitize(root([comment("note")]));
  assert.equal(result.deleted.comment, 1);
  assert.ok(!result.html.includes("<!--"));
});

test("si_sanitize_keeps_iframe_svg_form_hidden", () => {
  const tree = root([
    new StubNode("iframe"),
    new StubNode("svg"),
    new StubNode("form"),
    new StubNode("div", { hidden: "" }),
  ]);
  const result = sanitize(tree);
  assert.ok(result.html.includes("<iframe"));
  assert.ok(result.html.includes("<svg"));
  assert.ok(result.html.includes("<form"));
  assert.ok(result.html.includes("hidden"));
});

test("si_data_uri_small_blanked", () => {
  const tree = root([new StubNode("img", { src: "data:image/png;base64,AA" })]);
  const result = sanitize(tree);
  assert.equal(result.blanked.src, 1);
  assert.ok(!result.html.includes("data:image"));
});

test("si_data_uri_https_kept", () => {
  const tree = root([new StubNode("img", { src: "https://example.com/a.png" })]);
  const result = sanitize(tree);
  assert.equal(result.blanked.src, 0);
  assert.ok(result.html.includes("https://example.com/a.png"));
});

test("si_data_uri_srcset_blanked", () => {
  const tree = root([new StubNode("img", { srcset: "data:image/png;base64,AA 1x" })]);
  const result = sanitize(tree);
  assert.equal(result.blanked.srcset, 1);
  assert.ok(!result.html.includes("data:image"));
});

test("si_data_uri_figcaption_kept", () => {
  const tree = root([
    new StubNode("figure", {}, [
      new StubNode("img", { src: "data:image/png;base64,AA" }),
      new StubNode("figcaption"),
    ]),
  ]);
  const result = sanitize(tree);
  assert.ok(result.html.includes("<figcaption"));
  assert.equal(tree.querySelectorAll("img").length, 1);
});

test("si_url_strips_fragment", () => {
  assert.deepEqual(normalizeUrl("https://example.com/a#anchor"), {
    ok: true,
    url: "https://example.com/a",
  });
});

test("si_url_keeps_query", () => {
  assert.deepEqual(normalizeUrl("https://example.com/a?x=1"), {
    ok: true,
    url: "https://example.com/a?x=1",
  });
});

test("si_url_rejects_file", () => {
  assert.equal(normalizeUrl("file:///tmp/a.html").code, "bad_scheme");
});

test("si_url_rejects_too_long", () => {
  const long = "https://example.com/" + "a".repeat(2048);
  assert.equal(normalizeUrl(long).code, "too_long");
});

test("si_url_rejects_control", () => {
  assert.equal(normalizeUrl("https://example.com/\u0001").code, "control_char");
});

test("si_port_accepts_1024", () => {
  assert.deepEqual(validatePort("1024"), { ok: true, port: 1024 });
});

test("si_port_rejects_zero", () => {
  assert.equal(validatePort("0").ok, false);
});

test("si_port_rejects_65536", () => {
  assert.equal(validatePort("65536").ok, false);
});

test("si_payload_two_keys", () => {
  const result = buildBody("https://example.com/a", "<p>x</p>");
  assert.deepEqual(Object.keys(JSON.parse(result.body)), ["url", "html"]);
});

test("si_payload_chinese_bytes", () => {
  const result = buildBody("https://example.com/a", "中文");
  assert.ok(result.bytes > "中文".length);
});

test("si_payload_under_limit", () => {
  const result = buildBody("https://example.com/a", "a".repeat(5242800));
  assert.equal(result.tooLarge, false);
});

test("si_payload_over_limit", () => {
  const result = buildBody("https://example.com/a", "a".repeat(5242881));
  assert.equal(result.tooLarge, true);
});

test("si_notice_202", () => {
  assert.equal(noticeOf(202, "ingest.accepted", "http").id, "N-00");
});

test("si_notice_401", () => {
  assert.equal(noticeOf(401, "ingest.token_invalid", "http").id, "N-02");
});

test("si_notice_413", () => {
  assert.equal(noticeOf(413, "ingest.body_too_large", "http").id, "N-08");
});

test("si_notice_403", () => {
  assert.equal(noticeOf(403, "ingest.host_rejected", "http").id, "N-10");
});

test("si_notice_network", () => {
  assert.equal(noticeOf(0, "", "network").id, "N-02");
});
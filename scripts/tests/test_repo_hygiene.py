"""仓库卫生与语言分层的负向用例：M-06/M-07/M-12…M-15、L5 越界与 I-1…I-4。"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_repo_hygiene
from tests import support


class TestRepoHygiene(unittest.TestCase):
    def test_forward_all_checks_pass(self):
        with support.temp_repo() as root:
            for name, check_fn, (ok, evidence, details) in check_repo_hygiene.run_checks(root):
                self.assertTrue(ok, f"{name}: {evidence} {details}")

    def test_m06_ts_in_crates_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "crates/sc-core/src/x.ts", "export {};\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("L1 不允许 .ts", "\n".join(details))

    def test_m07_abs_path_is_red(self):
        with support.temp_repo() as root:
            marker = "/" + "Users/" + "somebody"
            justfile = root / "justfile"
            justfile.write_text(justfile.read_text(encoding="utf-8") + f"\n# {marker}\n", encoding="utf-8")
            ok, evidence, details = check_repo_hygiene.check_abs_path(root)
            self.assertFalse(ok)
            self.assertIn("绝对路径", "\n".join(details))

    def test_m12_sh_in_scripts_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "scripts/x.sh", "echo x\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("L2 不允许 .sh", "\n".join(details))

    def test_m13_third_party_import_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "scripts/sneaky.py", "import requests\n")
            ok, evidence, details = check_repo_hygiene.check_script_stdlib_only(root)
            self.assertFalse(ok)
            self.assertIn("非标准库依赖 requests", "\n".join(details))

    def test_m14_py_in_crates_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "crates/sc-core/src/model.py", "VALUE = 1\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("L1 不允许 .py", "\n".join(details))

    def test_m15_pyproject_dependency_is_red(self):
        with support.temp_repo() as root:
            support.write(
                root / "scripts/pyproject.toml",
                '[project]\nname = "scverify"\nrequires-python = ">=3.11"\ndependencies = ["pyyaml"]\n',
            )
            ok, evidence, details = check_repo_hygiene.check_py_deps_empty(root)
            self.assertFalse(ok)
            self.assertIn("pyyaml", "\n".join(details))

    def test_l5_platform_binding_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "ui/bridge/bridge.js", "// bridge\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("L5", "\n".join(details))

    def test_l4_markdown_is_allowed(self):
        with support.temp_repo() as root:
            support.write(root / "README.md", "# 说明\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertTrue(ok, details)

    def test_invariants_i1_to_i4(self):
        with support.temp_repo() as root:
            lines = check_repo_hygiene.invariant_lines(root)
            rust_count = len(list((root / "crates").rglob("*.rs")))
            py_count = len(list((root / "scripts").rglob("*.py")))
            self.assertIn(f"I-1 rust_sources={rust_count} suffixes=[.rs]", lines)
            self.assertIn(f"I-2 tool_sources={py_count} suffixes=[.py]", lines)
            self.assertIn(f"I-3 nonrust_tool_sources={py_count} all_in=tool_layer", lines)
            self.assertTrue(
                any(
                    line.startswith("I-3b platform_binding_sources=")
                    and line.endswith("all_in=apps_extension")
                    for line in lines
                )
            )
            self.assertIn("I-3c other_nonrust_sources=0", lines)
            self.assertIn("I-4 forbidden_hits=0", lines)

    def test_skeleton_phase_crate_can_exit_scope(self):
        with support.temp_repo() as root:
            entry = root / "crates/sc-core/src/lib.rs"
            entry.write_text(
                "//! 职责：测试用。\n//! 组件：A7。\n//! 本 crate 不做：无。\n\npub struct KpId;\n",
                encoding="utf-8",
            )

            original = set(check_repo_hygiene.SKELETON_PHASE_CRATES)
            check_repo_hygiene.SKELETON_PHASE_CRATES.add("sc-core")
            try:
                self.assertFalse(check_repo_hygiene.check_skeleton_size(root)[0])
                check_repo_hygiene.SKELETON_PHASE_CRATES.discard("sc-core")
                self.assertTrue(check_repo_hygiene.check_skeleton_size(root)[0])
            finally:
                check_repo_hygiene.SKELETON_PHASE_CRATES.clear()
                check_repo_hygiene.SKELETON_PHASE_CRATES.update(original)

    def test_l4_crate_readme_is_allowed(self):
        with support.temp_repo() as root:
            support.write(root / "crates/sc-core/README.md", "# 说明\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertTrue(ok, details)
            layer = check_repo_hygiene.layer_of("crates/sc-core/README.md")
            self.assertEqual(layer.layer_id, "L4")

    def test_i4_forbidden_set_includes_sh(self):
        with support.temp_repo() as root:
            support.write(root / "scripts/x.sh", "echo x\n")
            ok, evidence, details = check_repo_hygiene.check_forbidden_artifacts(root)
            self.assertFalse(ok)
            self.assertIn("hits=1", evidence)
            self.assertIn(".sh", "\n".join(details))

    def test_l6_html_json_md_allowed(self):
        with support.temp_repo() as root:
            support.write(root / "fixtures/web/a.html", "<html></html>\n")
            support.write(root / "fixtures/web/expected/a.json", "{}\n")
            support.write(root / "fixtures/web/expected/REVIEW.md", "# review\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertTrue(ok, details)

    def test_l6_unregistered_suffix_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "fixtures/web/a.yml", "a: 1\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("fixtures/web/a.yml", "\n".join(details))

    def test_l6_prefix_outside_fixtures_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "frontend/a.html", "<html></html>\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("frontend/a.html", "\n".join(details))

    def test_l6_content_cloud_keyword_is_red(self):
        with support.temp_repo() as root:
            keyword = "api" + "_key"
            support.write(root / "fixtures/web/bad.html", keyword + "\n")
            ok, evidence, details = check_repo_hygiene.check_cloud_keyword(root)
            self.assertFalse(ok)
            self.assertIn("红线词", "\n".join(details))

    def test_l6_content_abs_path_is_red(self):
        with support.temp_repo() as root:
            marker = "/" + "Users/" + "x"
            support.write(root / "fixtures/web/bad.html", marker + "\n")
            ok, evidence, details = check_repo_hygiene.check_abs_path(root)
            self.assertFalse(ok)

    def test_l6_content_js_artifact_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "fixtures/web/x.js", "console.log(1)\n")
            ok, evidence, details = check_repo_hygiene.check_forbidden_artifacts(root)
            self.assertFalse(ok)
            self.assertIn("hits=1", evidence)

    def test_extension_js_is_allowed(self):
        with support.temp_repo() as root:
            support.write(root / "apps/extension/sw.js", "console.log(1)\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertTrue(ok, details)

    def test_extension_ts_is_red(self):
        with support.temp_repo() as root:
            support.write(root / "apps/extension/x.ts", "const x = 1\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertFalse(ok)
            self.assertIn("T-12", "\n".join(details))

    def test_extension_manifest_and_artifact_allowed(self):
        with support.temp_repo() as root:
            support.write(root / "apps/extension/manifest.json", "{}\n")
            support.write(root / "apps/extension/lib/extract.js", "console.log(1)\n")
            ok, evidence, details = check_repo_hygiene.check_file_whitelist(root)
            self.assertTrue(ok, details)
            ok, evidence, details = check_repo_hygiene.check_forbidden_artifacts(root)
            self.assertTrue(ok, details)

    def test_extension_package_json_is_still_red(self):
        with support.temp_repo() as root:
            support.write(root / "apps/extension/package.json", "{}\n")
            ok, evidence, details = check_repo_hygiene.check_forbidden_artifacts(root)
            self.assertFalse(ok)


if __name__ == "__main__":
    unittest.main()
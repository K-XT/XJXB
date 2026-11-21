"""依赖方向断言的负向（mutation）与正向用例。

用例命名遵循 ``test_m<两位编号>_*``，可用 ``python3 -m unittest ... -k test_m01`` 单独复现。
所有用例基于 ``support.fake_metadata`` 的内存数据，不触碰真实仓库、不调用 cargo。
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import verify_deps
from scverify import contracts
from tests import support


class TestVerifyDeps(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.spec_path = support.REPO_ROOT / verify_deps.SPEC_RELATIVE
        cls.allowed = verify_deps.load_allowed_edges(cls.spec_path)

    def test_allowed_matrix_has_21_edges(self):
        self.assertEqual(len(self.allowed), contracts.EXPECTED_ALLOWED_EDGE_COUNT)

    def test_forward_all_checks_pass(self):
        original = contracts.EXTERNAL_DEPENDENCY_WHITELIST
        contracts.EXTERNAL_DEPENDENCY_WHITELIST = ()
        try:
            metadata = support.fake_metadata(edges=self.allowed)
            self.assertTrue(verify_deps.check_member_set(metadata)[0])
            self.assertTrue(verify_deps.check_edge_set(metadata, self.allowed)[0])
            self.assertTrue(verify_deps.check_reverse_edges(metadata, self.allowed)[0])
            self.assertTrue(verify_deps.check_leaf_purity(metadata, None)[0])
            self.assertTrue(verify_deps.check_agent_no_store(metadata, None)[0])
            self.assertTrue(verify_deps.check_no_cycle(metadata)[0])
            self.assertTrue(verify_deps.check_dev_edges(metadata)[0])
            self.assertTrue(verify_deps.check_external_deps(metadata)[0])
        finally:
            contracts.EXTERNAL_DEPENDENCY_WHITELIST = original

    def test_m01_extra_member_is_red(self):
        members = list(contracts.EXPECTED_MEMBER_NAMES) + ["sc-extra"]
        metadata = support.fake_metadata(member_names=members)
        ok, evidence, _ = verify_deps.check_member_set(metadata)
        self.assertFalse(ok)
        self.assertIn("期望 9，实际 10", evidence)

    def test_m02_core_depends_on_parser_is_red(self):
        edges = [*self.allowed, ("sc-core", "sc-parser")]
        metadata = support.fake_metadata(edges=edges)
        self.assertFalse(verify_deps.check_leaf_purity(metadata, None)[0])
        ok, evidence, _ = verify_deps.check_edge_set(metadata, self.allowed)
        self.assertFalse(ok)
        self.assertIn("unexpected=1", evidence)

    def test_m03_agent_depends_on_store_is_red(self):
        edges = [*self.allowed, ("sc-agent", "sc-store")]
        metadata = support.fake_metadata(edges=edges)
        ok, evidence, _ = verify_deps.check_agent_no_store(metadata, None)
        self.assertFalse(ok)
        self.assertIn("agent_store_edges=1", evidence)
        self.assertFalse(verify_deps.check_edge_set(metadata, self.allowed)[0])

    def test_m04_missing_ingest_edge_is_red(self):
        edges = [edge for edge in self.allowed if edge != ("sc-ingest", "sc-core")]
        metadata = support.fake_metadata(edges=edges)
        ok, evidence, _ = verify_deps.check_edge_set(metadata, self.allowed)
        self.assertFalse(ok)
        self.assertIn("missing=1", evidence)

    def test_m16_tampered_expected_count_is_red(self):
        original = contracts.EXPECTED_MEMBER_COUNT
        contracts.EXPECTED_MEMBER_COUNT = 10
        try:
            metadata = support.fake_metadata()
            ok, evidence, _ = verify_deps.check_member_set(metadata)
        finally:
            contracts.EXPECTED_MEMBER_COUNT = original
        self.assertFalse(ok)
        self.assertIn("期望 10，实际 9", evidence)


    def test_m17_unlisted_external_dependency_is_red(self):
        original = contracts.EXTERNAL_DEPENDENCY_WHITELIST
        contracts.EXTERNAL_DEPENDENCY_WHITELIST = ()
        try:
            metadata = support.fake_metadata(edges=self.allowed)
            metadata["packages"].append(
                {
                    "id": "registry+https://github.com/rust-lang/crates.io-index#redb@X.Y.Z",
                    "name": "redb",
                    "manifest_path": "/tmp/probe/redb/Cargo.toml",
                }
            )
            ok, evidence, details = verify_deps.check_external_deps(metadata)
        finally:
            contracts.EXTERNAL_DEPENDENCY_WHITELIST = original
        self.assertFalse(ok)
        self.assertIn("unlisted=1", evidence)
        self.assertIn("未登记外部依赖 redb", "\n".join(details))

    def test_m18_stale_whitelist_entry_is_red(self):
        metadata = support.fake_metadata(edges=self.allowed)
        original = contracts.EXTERNAL_DEPENDENCY_WHITELIST
        contracts.EXTERNAL_DEPENDENCY_WHITELIST = (
            contracts.ExternalDependency(
                name="ghost",
                version="=0.0.0",
                license="MIT",
                owner_task="T-08",
                kind="direct",
            ),
        )
        try:
            ok, evidence, details = verify_deps.check_external_deps(metadata)
        finally:
            contracts.EXTERNAL_DEPENDENCY_WHITELIST = original
        self.assertFalse(ok)
        self.assertIn("stale=1", evidence)
        self.assertIn("白名单条目未出现 ghost", "\n".join(details))


if __name__ == "__main__":
    unittest.main()

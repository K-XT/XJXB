"""CI 契约的负向用例：M-08 掩盖失败、M-09 删除 skipped 声明。"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_ci_contract
from tests import support

CI_PATH = support.REPO_ROOT / check_ci_contract.CI_RELATIVE
JUSTFILE_PATH = support.REPO_ROOT / "justfile"


class TestCiContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ci_text = CI_PATH.read_text(encoding="utf-8")
        cls.justfile_text = JUSTFILE_PATH.read_text(encoding="utf-8")

    def test_forward_all_checks_pass(self):
        for name, check_fn, (ok, evidence, details) in check_ci_contract.run_checks(
            self.ci_text, self.justfile_text
        ):
            self.assertTrue(ok, f"{name}: {evidence} {details}")

    def test_m08_continue_on_error_is_red(self):
        tampered = self.ci_text.replace(
            "      - name: 7 静态门禁（fmt / clippy / deny）\n        run: just check",
            "      - name: 7 静态门禁（fmt / clippy / deny）\n        continue-on-error: true\n        run: just check",
        )
        self.assertNotEqual(tampered, self.ci_text)
        ok, evidence, details = check_ci_contract.check_ci_no_masking(tampered)
        self.assertFalse(ok)
        self.assertIn("hits=1", evidence)
        self.assertIn("continue-on-error", "\n".join(details))

    def test_m09_missing_skipped_marker_is_red(self):
        tampered = self.ci_text.replace("[skipped][T-24]", "[skipped][T-99]")
        ok, evidence, details = check_ci_contract.check_ci_skipped_steps(tampered)
        self.assertFalse(ok)
        self.assertIn("skipped 步骤缺失：T-24", "\n".join(details))

    def test_duplicate_logic_in_verify_task_is_red(self):
        tampered = self.justfile_text.replace(
            "verify-deps:\n\tpython3 -B scripts/verify_deps.py",
            "verify-deps:\n\tpython3 -B scripts/verify_deps.py\n\tcargo metadata --format-version 1",
        )
        ok, evidence, details = check_ci_contract.check_no_duplicate_logic(tampered)
        self.assertFalse(ok)
        self.assertIn("含重复判定逻辑", "\n".join(details))


if __name__ == "__main__":
    unittest.main()
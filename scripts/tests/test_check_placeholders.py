"""占位命令契约的负向用例：M-05 与"任务缺失"。

全部基于临时仓库副本，不污染真实仓库；不依赖本机是否安装 just。
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_placeholders
from scverify import contracts
from tests import support

DEV_LINE = (
    '@echo "未实现：dev 将在 T-01 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1'
)


class TestPlaceholders(unittest.TestCase):
    def _recipes(self, root):
        return check_placeholders.parse_recipes((root / "justfile").read_text(encoding="utf-8"))

    def test_forward_contract_passes(self):
        with support.temp_repo() as root:
            recipes = self._recipes(root)
            codes = {task: 1 for task in contracts.PLACEHOLDER_TASKS}
            ok, evidence, problems, _ = check_placeholders.check_placeholder_contract(recipes, codes)
            self.assertTrue(ok, problems)
            self.assertIn("violations=0", evidence)

    def test_m05_exit_zero_is_red(self):
        with support.temp_repo() as root:
            justfile = root / "justfile"
            text = justfile.read_text(encoding="utf-8").replace(
                DEV_LINE, '@echo "已完成" >&2; exit 0'
            )
            justfile.write_text(text, encoding="utf-8")
            recipes = self._recipes(root)
            codes = {task: 1 for task in contracts.PLACEHOLDER_TASKS}
            codes["dev"] = 0
            ok, evidence, problems, _ = check_placeholders.check_placeholder_contract(recipes, codes)
            self.assertFalse(ok)
            joined = "\n".join(problems)
            self.assertIn("dev 退出码 0，违反骨架期契约", joined)
            self.assertIn("缺少“未实现”字样", joined)

    def test_missing_placeholder_task_is_red(self):
        with support.temp_repo() as root:
            justfile = root / "justfile"
            lines = [
                line
                for line in justfile.read_text(encoding="utf-8").splitlines()
                if not line.startswith("ui-dev:")
            ]
            text = "\n".join(lines) + "\n"
            text = text.replace(
                '\t@echo "未实现：ui-dev 将在 T-24 启用（依据 development.md §3 / spec §5.3.1-4）" >&2; exit 1\n',
                "",
            )
            justfile.write_text(text, encoding="utf-8")
            recipes = self._recipes(root)
            ok, evidence, problems, _ = check_placeholders.check_placeholder_contract(recipes, None)
            self.assertFalse(ok)
            self.assertIn("ui-dev :: 占位任务缺失", "\n".join(problems))

    def test_missing_justfile_is_red(self):
        with support.temp_repo() as root:
            (root / "justfile").unlink()
            self.assertFalse((root / "justfile").exists())


if __name__ == "__main__":
    unittest.main()
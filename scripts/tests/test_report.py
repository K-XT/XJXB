"""输出契约与确定性：SUMMARY exit 与返回值一致、同一输入两次输出逐字节相同。"""

import io
import unittest
from contextlib import redirect_stdout

from scverify import report


class TestReportContract(unittest.TestCase):
    def test_summary_exit_matches_return(self):
        cases = ((9, 0, 0), (8, 1, 2), (0, 0, 3))
        for passed, failed, code in cases:
            buffer = io.StringIO()
            with redirect_stdout(buffer):
                returned = report.summary(passed, failed, code)
            self.assertEqual(returned, code)
            self.assertIn(f"SUMMARY passed={passed} failed={failed} exit={code}", buffer.getvalue())

    def test_deterministic_output_across_two_runs(self):
        outputs = []
        for _ in range(2):
            buffer = io.StringIO()
            with redirect_stdout(buffer):
                report.report_pass("成员集合精确为 9", "check_member_set", "members=9")
                report.report_fail("边集差集为空", "check_edge_set", "missing=1")
                report.summary(8, 1, 2)
            outputs.append(buffer.getvalue())
        self.assertEqual(outputs[0], outputs[1])

    def test_report_line_shape(self):
        buffer = io.StringIO()
        with redirect_stdout(buffer):
            report.report_pass("成员集合精确为 9", "check_member_set", "members=9 names=sc-agent")
        self.assertEqual(
            buffer.getvalue().strip(),
            "[PASS] 成员集合精确为 9 (check_member_set) :: members=9 names=sc-agent",
        )


if __name__ == "__main__":
    unittest.main()
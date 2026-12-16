"""Reject empty, skipped or expected-failure Apple test runs even after exit zero."""

import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from verify_apple import inspect_controls


class AppleVerificationTests(unittest.TestCase):
    def inspect(self, summary):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "summary.json"
            path.write_text(json.dumps(summary))
            return inspect_controls(path)

    def test_three_native_cases_pass_without_skips(self):
        summary = {"result": "Passed", "totalTestCount": 3, "passedTests": 3,
                   "failedTests": 0, "skippedTests": 0, "expectedFailures": 0}
        self.assertEqual(self.inspect(summary), summary)

    def test_passed_label_does_not_allow_empty_partial_or_skipped_runs(self):
        for total, passed, skipped in [(0, 0, 0), (2, 2, 0), (3, 2, 1), (4, 3, 1)]:
            with self.subTest(total=total, passed=passed, skipped=skipped), self.assertRaises(RuntimeError):
                self.inspect({"result": "Passed", "totalTestCount": total, "passedTests": passed,
                              "failedTests": 0, "skippedTests": skipped, "expectedFailures": 0})

    def test_expected_failures_and_missing_counts_are_not_full_passes(self):
        for summary in [None, {}, {"result": "Passed"},
                        {"result": "Passed", "totalTestCount": 3, "passedTests": 3,
                         "failedTests": 0, "skippedTests": 0, "expectedFailures": 1}]:
            with self.subTest(summary=summary), self.assertRaises(RuntimeError):
                self.inspect(summary)

    def test_invalid_summary_is_a_validation_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "summary.json"
            for content in ["", "not JSON"]:
                path.write_text(content)
                with self.subTest(content=content), self.assertRaises(RuntimeError):
                    inspect_controls(path)

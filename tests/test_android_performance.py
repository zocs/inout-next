"""Check performance evidence parsing, including invalid and empty samples."""

from pathlib import Path
import sys
import unittest
import tempfile
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from verify_android_performance import cpu, frames, memory, percentile, system_idle
from verify_android_runtime import Probe


class PerformanceEvidenceTests(unittest.TestCase):
    def test_frame_duration_uses_completed_minus_intended_and_excludes_flagged_frames(self):
        text = ("Total frames rendered: 3\nJanky frames: 1 (33.33%)\n"
                "Flags,IntendedVsync,Vsync,FrameCompleted,\n"
                "0,1000000000,1002000000,1010000000,\n"
                "0,2000000000,2002000000,2030000000,\n"
                "1,3000000000,3002000000,3990000000,\n")
        result = frames(text)
        self.assertEqual(result["rendered_frames"], 3)
        self.assertEqual(result["timestamp_samples"], 2)
        self.assertEqual(result["frame_ms_p50"], 20)
        self.assertEqual(result["frame_ms_p95"], 29)
        self.assertEqual(result["frame_ms_max"], 30)

    def test_zero_idle_frames_are_valid_without_invented_frame_time(self):
        result = frames("Total frames rendered: 0\nJanky frames: 0 (0%)\n")
        self.assertEqual(result["rendered_frames"], 0)
        self.assertIsNone(result["frame_ms_p95"])

    def test_missing_or_inconsistent_frame_evidence_is_rejected(self):
        for text in ["device offline", "Total frames rendered: 1\nJanky frames: 2\n",
                     "Total frames rendered: 1\nJanky frames: 0\n"]:
            with self.subTest(text=text), self.assertRaises(ValueError):
                frames(text)

    def test_memory_uses_pss_and_does_not_confuse_rss(self):
        self.assertEqual(memory("TOTAL PSS: 10240 TOTAL RSS: 20000"), {"app_pss_kib": 10240})
        self.assertEqual(memory("    TOTAL 5120 1024 200"), {"app_pss_kib": 5120})
        with self.assertRaises(ValueError):
            memory("TOTAL RSS: 20000")

    def test_top_uses_last_sample_and_identified_cpu_column(self):
        text = "PID USER [%CPU] ARGS\n42 u0 19.0 app\nPID USER %CPU ARGS\n42 u0 2.5 app\n"
        self.assertEqual(cpu(text, 42), 2.5)
        with self.assertRaises(ValueError):
            cpu(text, 43)

    def test_android_combined_state_and_cpu_heading_preserves_column_positions(self):
        text = ("PID USER PR NI VIRT RES SHR S[%CPU] %MEM TIME+ ARGS\n"
                "42 u0_a216 10 -10 31G 163M 115M S 0.0 6.6 0:07.04 app\n"
                "PID USER PR NI VIRT RES SHR S[%CPU] %MEM TIME+ ARGS\n"
                "42 u0_a216 10 -10 31G 163M 115M S 1.0 6.6 0:07.04 app\n")
        self.assertEqual(cpu(text, 42), 1.0)

    def test_percentiles_keep_small_samples_and_empty_data_explicit(self):
        self.assertEqual(percentile([30, 10], 50), 20)
        self.assertEqual(percentile([12], 95), 12)
        self.assertIsNone(percentile([], 95))

    def test_system_idle_accounts_for_all_guest_cores_and_last_sample(self):
        self.assertEqual(system_idle("200%cpu 6%idle\n200%cpu 186%idle"), 0.93)
        with self.assertRaises(ValueError):
            system_idle("top failed")

    def test_gesture_dimensions_use_the_active_display_override(self):
        probe = Probe(Path("adb"), "emulator-5554", "test", Path("."))
        probe.command = lambda *args: "Physical size: 1080x2400\nOverride size: 720x1600"
        self.assertEqual(probe.size(), (720, 1600))

    def test_accessibility_retries_missing_fresh_dump_without_reading_another_trial(self):
        with tempfile.TemporaryDirectory() as temporary:
            probe = Probe(Path("adb"), "emulator-5554", "test", Path(temporary))
            other = Probe(Path("adb"), "emulator-5554", "test", Path(temporary))
            self.assertNotEqual(probe.dump_prefix, other.dump_prefix)
            paths = []
            def command(*args, check=True):
                if args[1] == "uiautomator":
                    paths.append(args[-1])
                    return "ERROR: UI was not idle" if len(paths) == 1 else "Dumped"
                if len(paths) == 1:
                    raise RuntimeError("cat: No such file or directory")
                return '<hierarchy><node text="Ready" /></hierarchy>'
            probe.command = command
            with patch("verify_android_runtime.time.sleep"):
                tree = probe.tree()
            self.assertEqual(tree.find("node").get("text"), "Ready")
            self.assertEqual(len(set(paths)), 2)
            self.assertIn("UI was not idle", (Path(temporary) / "accessibility-001.log").read_text())


if __name__ == "__main__":
    unittest.main()

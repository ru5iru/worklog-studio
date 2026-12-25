import subprocess
import unittest
from unittest.mock import patch

from check_environment import probe_native


class NativeProbeTests(unittest.TestCase):
    def test_compile_failure_never_executes_output(self):
        with patch('check_environment.subprocess.run', return_value=subprocess.CompletedProcess([], 1)) as run:
            self.assertFalse(probe_native())
            self.assertEqual(run.call_count, 1)
        with patch('check_environment.subprocess.run', side_effect=subprocess.TimeoutExpired('rustc', 120)):
            self.assertFalse(probe_native())

    def test_only_successful_expected_native_response_passes(self):
        compiled = subprocess.CompletedProcess([], 0)
        for code, text, expected in ((0, 'wls-native-link-ok\n', True), (1, 'wls-native-link-ok', False), (0, 'wrong response', False)):
            with self.subTest(code=code, text=text), patch('check_environment.subprocess.run', side_effect=[compiled, subprocess.CompletedProcess([], code, stdout=text)]):
                self.assertEqual(probe_native(), expected)


if __name__ == '__main__':
    unittest.main()

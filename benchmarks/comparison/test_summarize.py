import contextlib
import io
import tempfile
import unittest
from pathlib import Path

from summarize import summarize


def fixture():
    return "\n".join(
        line
        for r in range(1, 7)
        for line in [
            f"round {r}",
            *(
                f"{library} scenario-{s}: {value} ns/op"
                for s in range(10)
                for library, value in [("potentia", 2), ("bitflags", 4)]
            ),
        ]
    )


class SummaryTests(unittest.TestCase):
    def run_summary(self, content):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "results.txt"
            path.write_text(content, encoding="utf-8")
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                summarize(path)
            return output.getvalue()

    def test_complete_samples(self):
        output = self.run_summary(fixture())
        self.assertEqual(output.count("2.000 | 4.000 | 0.500"), 10)

    def test_missing_sample(self):
        with self.assertRaises(ValueError):
            self.run_summary(fixture().rsplit("\n", 1)[0])

    def test_duplicate_sample(self):
        with self.assertRaises(ValueError):
            self.run_summary(fixture() + "\nbitflags scenario-7: 4 ns/op")

    def test_zero_sample(self):
        with self.assertRaises(ValueError):
            self.run_summary(fixture().replace("2 ns/op", "0 ns/op", 1))


if __name__ == "__main__":
    unittest.main()

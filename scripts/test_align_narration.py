"""python -B scripts/test_align_narration.py (no model needed)"""
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("align", Path(__file__).with_name("align-narration.py"))
align = importlib.util.module_from_spec(spec)
spec.loader.exec_module(align)


def word(w, start, end, confidence=0.9):
    return {"w": w, "start": start, "end": end, "confidence": confidence}


class AlignTest(unittest.TestCase):
    def test_thousands_become_one_number_with_the_lowest_confidence(self):
        got = align.merge_numbers([word("7", 0, .2), word("260", .2, .5, .5), word("milliards", .5, 1)])
        self.assertEqual([(w["w"], w["confidence"]) for w in got], [("7 260", .5), ("milliards", .9)])

    def test_separate_numbers_stay_separate(self):
        self.assertEqual([w["w"] for w in align.merge_numbers([word("1", 0, .5), word(",3", .5, 1)])], ["1,3"])
        self.assertEqual(len(align.merge_numbers([word("En", 0, .1), word("2025", .1, .5), word("207", .6, 1)])), 3)
        self.assertEqual(len(align.merge_numbers([word("7", 0, .2), word("260", 1, 1.4)])), 2)

    def test_overlaps_and_empty_words_are_fixed_and_counted(self):
        got, adjusted = align.to_samples([word("a", 0, .5), word("b", .4, .4), word("c", 1, 1.5)], 48000, 96000)
        self.assertEqual(adjusted, 1)
        for x, y in zip(got, got[1:]):
            self.assertLessEqual(x["end"], y["start"])
        self.assertTrue(all(w["end"] > w["start"] for w in got))

    def test_a_word_starts_with_the_voice(self):
        got, moved = align.start_with_voice([word("Cette", 3.6, 4.1), word("somme", 4.1, 4.4), word("bruit", 9, 9.5)], [(4.0, 5.0)])
        self.assertEqual(([w["start"] for w in got], moved), ([4.0, 4.1, 9], 1))

    def test_the_script_gives_the_spelling_and_never_the_time(self):
        got, doubts = align.spell([word("Tokio", 0, .5, .4), word("l'", 1, 1.2), word("adition", 1.2, 2), word("7 260", 2, 3)], "Tokyo, l'adition 7 260")
        self.assertEqual([(w["w"], w["start"]) for w in got], [("Tokyo,", 0), ("l'adition", 1), ("7\u202f260", 2)])
        self.assertEqual(doubts, [])

    def test_what_differs_from_the_script_is_listed(self):
        got, doubts = align.spell([word("un", 0, .5), word("chat", .5, 1), word("noir", 1, 2)], "un chat vraiment très noir")
        self.assertEqual([w["w"] for w in got], ["un", "chat", "noir"])
        self.assertEqual([d["script"] for d in doubts], ["vraiment très"])
        got, doubts = align.spell([word("un", 0, .5), word("chat", .5, 1)], "un bateau")
        self.assertEqual(([w["w"] for w in got], len(doubts)), (["un", "chat"], 1))

    def test_subtitles_follow_the_sentences(self):
        words = [{"w": w, "start": i * 100, "end": i * 100 + 90} for i, w in enumerate("Bonjour. Et voilà".split())]
        self.assertEqual(align.srt(words, 100), "1\n00:00:00,000 --> 00:00:00,900\nBonjour.\n\n2\n00:00:01,000 --> 00:00:02,900\nEt voilà\n")

    def test_corrections_are_exact_or_refused(self):
        fix = [{"at": 0.1, "heard": "date", "write": "dette"}, {"at": 1, "heard": "org", "write": ""}]
        got = align.correct([word("date", 0, .5, .4), word("org", 1, 2)], fix)
        self.assertEqual([(w["w"], w["confidence"]) for w in got], [("dette", .4)])
        self.assertEqual(align.correct([word("Ça", 28.6, 29.4)], [{"at": 28.6, "heard": "Ça", "write": "Ça", "start": 29}])[0]["start"], 29)
        with self.assertRaises(ValueError):
            align.correct([word("date", 5, 6)], fix)

    def test_a_reviewed_word_is_marked_and_no_other(self):
        fix = [{"at": 0, "heard": "a", "write": "a", "reviewed": True}]
        got, _ = align.to_samples(align.correct([word("a", 0, .5, .3), word("b", .5, 1)], fix), 48000, 96000)
        self.assertEqual([w.get("reviewed") for w in got], [True, None])

    def test_a_word_after_the_end_is_an_error(self):
        with self.assertRaises(ValueError):
            align.to_samples([word("a", 3, 4)], 48000, 96000)


unittest.main()

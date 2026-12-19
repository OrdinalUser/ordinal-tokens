import re
import unittest

import ordinal_tokens as ot


class TokensTest(unittest.TestCase):
    def test_default_flavor_exists(self):
        self.assertIn(ot.DEFAULT_FLAVOR, ot.FLAVORS)
        self.assertEqual(next(iter(ot.FLAVORS)), ot.DEFAULT_FLAVOR)

    def test_every_role_is_a_valid_color(self):
        for roles in ot.FLAVORS.values():
            for name in roles.__dataclass_fields__:
                color = getattr(roles, name)
                self.assertRegex(color.hex, re.compile(r"^#[0-9a-f]{6}$"))
                self.assertEqual(color.hex, "#%02x%02x%02x" % color.rgb)

    def test_every_background_role_has_on_partner(self):
        fields = set(ot.Roles.__dataclass_fields__)
        for name in ("primary", "error", "warning", "success", "info", "brand"):
            for f in (name, f"{name}_container"):
                self.assertIn(f"on_{f}", fields)


if __name__ == "__main__":
    unittest.main()

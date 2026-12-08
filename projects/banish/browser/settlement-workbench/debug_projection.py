"""Validation-only parser for the retained Rust Debug subset; never app policy.

This translates the independent original oracle into field values so omitted or
mis-projected fields cannot pass merely because native/WASM adapters agree.
It does not execute source, infer simulation rules, sort arrays or drop fields.
"""
import json
import re
import struct


class Parser:
    def __init__(self, source):
        self.source = source
        self.pos = 0

    def ws(self):
        while self.pos < len(self.source) and self.source[self.pos].isspace():
            self.pos += 1

    def take(self, token):
        self.ws()
        assert self.source.startswith(token, self.pos), (self.pos, token)
        self.pos += len(token)

    def series(self, close):
        values = []
        self.ws()
        while not self.source.startswith(close, self.pos):
            values.append(self.value())
            self.ws()
            if self.source.startswith(',', self.pos):
                self.pos += 1
                self.ws()
            else:
                break
        self.take(close)
        return values

    def value(self):
        self.ws()
        char = self.source[self.pos]
        if char == '"':
            value, self.pos = json.JSONDecoder().raw_decode(self.source, self.pos)
            return value
        if char in '([':
            self.pos += 1
            return self.series(')' if char == '(' else ']')
        number = re.match(r'-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?', self.source[self.pos:])
        if number:
            raw = number[0]
            self.pos += len(raw)
            return float(raw) if any(c in raw for c in '.eE') else int(raw)
        name = re.match(r'[A-Za-z_][A-Za-z0-9_]*', self.source[self.pos:])
        assert name, self.pos
        name = name[0]
        self.pos += len(name)
        self.ws()
        if name == 'None':
            return None
        if name in ('true', 'false'):
            return name == 'true'
        if self.source.startswith('(', self.pos):
            self.pos += 1
            values = self.series(')')
            assert len(values) == 1
            return values[0] if name == 'Some' else {name: values[0]}
        if self.source.startswith('{', self.pos):
            self.pos += 1
            result = {}
            self.ws()
            while not self.source.startswith('}', self.pos):
                field = re.match(r'[A-Za-z_][A-Za-z0-9_]*', self.source[self.pos:])[0]
                self.pos += len(field)
                self.take(':')
                assert field not in result
                result[field] = self.value()
                self.ws()
                if self.source.startswith(',', self.pos):
                    self.pos += 1
                    self.ws()
                else:
                    break
            self.take('}')
            return result
        return name


def parse(source):
    parser = Parser(source)
    value = parser.value()
    parser.ws()
    assert parser.pos == len(source)
    return value


def exact(expected, actual, location='native'):
    assert type(expected) is type(actual), (location, type(expected), type(actual))
    if isinstance(expected, dict):
        assert expected.keys() == actual.keys(), (location, expected.keys(), actual.keys())
        for key in expected:
            exact(expected[key], actual[key], location + '.' + key)
    elif isinstance(expected, list):
        assert len(expected) == len(actual), location
        for index, (left, right) in enumerate(zip(expected, actual)):
            exact(left, right, location + '[' + str(index) + ']')
    elif isinstance(expected, float):
        assert struct.pack('>d', expected) == struct.pack('>d', actual), location
    else:
        assert expected == actual, location

package org.example;

import  java.nio.file.Files;
import java.io.IOException;
import java.nio.file.Path;

public class Main {
    static int bestPeriod(String s) {
        s = s.replaceAll("^\\?+|\\?+$", "");
        if (s.isEmpty()) {
            return 1;
        }

        StringBuilder pattern = null;

        for (int i = 1; i <= s.length(); i++) {
            pattern = new StringBuilder(s.substring(0, i));

            boolean eq = true;
            for (int j = i; j < s.length(); j += pattern.length()) {
                for (int k = 0; k < pattern.length() &&  j + k < s.length(); k++) {
                    if (pattern.charAt(k) == '?') {
                        pattern.setCharAt(k, s.charAt(j + k));
                    } else if (s.charAt(j + k) != '?' && pattern.charAt(k) != s.charAt(j + k)) {
                        eq = false;
                        break;
                    }
                }
                if (!eq) {
                    break;
                }
            }

            if (eq) {
                return pattern.length();
            }
        }

        return pattern.length();
    }

    static void main() throws IOException {
        var lines = Files.readAllLines(Path.of("./input"));
        var ans = 0;

        for (var line: lines) {
            int next = bestPeriod(line);
            IO.println(next);
            ans += next;
        }
        IO.println(ans);
    }
}


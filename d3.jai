#import "Basic";
#import "File";
#import "String";

char :: (s: string) -> u8 #expand {
    #assert s.count == 1 "1 length strings allowed for chars";
    return s[0];
}

inside :: (i: int, begin: int, end: int) -> bool {
    return begin <= i && i < end;
}

main :: () {
    file := file_open("input");
    input := read_entire_file(file);
    lines := split(string.{data=input.data, count=input.count-1}, "\n"); // ??

    m := lines.count;
    n := lines[0].count;
    ans := 0;

    for i: 0..m-1 {
        for j: 0..n-1 {
            if lines[i][j] != char("#") {
                continue;
            }

            k := 1;
            while i + k < m && j + k < n {
                i1, j1 := i, j + k;
                i2, j2 := i + k, j + k;
                i3, j3 := i + k, j;

                while (
                    inside(i1, 0, m) &&
                    inside(i2, 0, m) &&
                    inside(j2, 0, n) &&
                    inside(j3, 0, n)
                ) {
                    if (
                        lines[i1][j1] == char("#") &&
                        lines[i2][j2] == char("#") &&
                        lines[i3][j3] == char("#")
                    ) {
                        ans += 1;
                    }

                    i1 += 1;
                    i2 += 1;
                    j2 -= 1;
                    j3 -= 1;
                }
                k += 1;
            }
        }
    }

    print("%", ans);
}

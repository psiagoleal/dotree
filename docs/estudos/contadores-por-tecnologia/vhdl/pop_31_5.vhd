-- pop_31_5: same ports as counter_31_5, described only by its function
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pop_31_5 is
    port (
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15, x16, x17, x18, x19, x20, x21, x22, x23, x24, x25, x26, x27, x28, x29, x30 : in std_logic;
        y0, y1, y2, y3, y4 : out std_logic
    );
end pop_31_5;

architecture behavioral of pop_31_5 is
    function b(v : std_logic) return unsigned is
    begin
        if v = '1' then return to_unsigned(1, 5); else return to_unsigned(0, 5); end if;
    end function;
    signal c : unsigned(4 downto 0);
begin
    c <= b(x0) + b(x1) + b(x2) + b(x3) + b(x4) + b(x5) + b(x6) + b(x7) + b(x8) + b(x9) + b(x10) + b(x11) + b(x12) + b(x13) + b(x14) + b(x15) + b(x16) + b(x17) + b(x18) + b(x19) + b(x20) + b(x21) + b(x22) + b(x23) + b(x24) + b(x25) + b(x26) + b(x27) + b(x28) + b(x29) + b(x30);
    y0 <= c(0);
    y1 <= c(1);
    y2 <= c(2);
    y3 <= c(3);
    y4 <= c(4);
end architecture behavioral;

-- pop_15_4: same ports as counter_15_4, described only by its function
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pop_15_4 is
    port (
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14 : in std_logic;
        y0, y1, y2, y3 : out std_logic
    );
end pop_15_4;

architecture behavioral of pop_15_4 is
    function b(v : std_logic) return unsigned is
    begin
        if v = '1' then return to_unsigned(1, 4); else return to_unsigned(0, 4); end if;
    end function;
    signal c : unsigned(3 downto 0);
begin
    c <= b(x0) + b(x1) + b(x2) + b(x3) + b(x4) + b(x5) + b(x6) + b(x7) + b(x8) + b(x9) + b(x10) + b(x11) + b(x12) + b(x13) + b(x14);
    y0 <= c(0);
    y1 <= c(1);
    y2 <= c(2);
    y3 <= c(3);
end architecture behavioral;

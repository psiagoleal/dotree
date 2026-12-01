-- pop_7_3: same ports as counter_7_3, described only by its function
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity pop_7_3 is
    port (
        x0, x1, x2, x3, x4, x5, x6 : in std_logic;
        y0, y1, y2 : out std_logic
    );
end pop_7_3;

architecture behavioral of pop_7_3 is
    function b(v : std_logic) return unsigned is
    begin
        if v = '1' then return to_unsigned(1, 3); else return to_unsigned(0, 3); end if;
    end function;
    signal c : unsigned(2 downto 0);
begin
    c <= b(x0) + b(x1) + b(x2) + b(x3) + b(x4) + b(x5) + b(x6);
    y0 <= c(0);
    y1 <= c(1);
    y2 <= c(2);
end architecture behavioral;

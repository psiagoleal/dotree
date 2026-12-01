-- half_adder - half adder (HA): s = x xor y; k = x and y
library ieee;
use ieee.std_logic_1164.all;

entity half_adder is
    port (
        x, y : in  std_logic;
        s, k : out std_logic
    );
end half_adder;

architecture rtl of half_adder is
begin
    s <= x xor y;
    k <= x and y;
end architecture rtl;

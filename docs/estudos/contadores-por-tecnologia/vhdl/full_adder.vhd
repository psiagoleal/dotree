-- full_adder - somador completo (FA): s = x xor y xor z; k = maioria(x, y, z)
library ieee;
use ieee.std_logic_1164.all;

entity full_adder is
    port (
        x, y, z : in  std_logic;
        s, k    : out std_logic
    );
end full_adder;

architecture rtl of full_adder is
begin
    s <= x xor y xor z;
    k <= (x and y) or (x and z) or (y and z);
end architecture rtl;

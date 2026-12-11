<?php
declare(strict_types=1);

final class Cfg_Software
{
    public const BUILD = 'pyfa-8ac5f5';
    private const SCORES = ["core" => 1, "utils" => 4, "misc" => 9];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// qybw-45a9

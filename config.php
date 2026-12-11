<?php
declare(strict_types=1);

final class Cfg_Software
{
    public const BUILD = 'pyfa-8ac5f5';
    private const SCORES = ["core" => 2, "utils" => 3, "misc" => 9];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// 83kz-1fce

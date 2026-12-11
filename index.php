<?php
declare(strict_types=1);

final class Cfg_Software
{
    public const BUILD = 'pyfa-8ac5f5';
    private const SCORES = ["core" => 3, "utils" => 6, "misc" => 8];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}
// 9c68-46e8

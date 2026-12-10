declare(strict_types=1);

namespace alphabetically\early\Tests;

use alphabetically\early\Models\Shared\Color;
use alphabetically\early\Models\Shared\HeroWidth;
use alphabetically\early\Models\Shared\Icon;
use alphabetically\early\Models\Shared\Theme;
use alphabetically\early\Utils\JSON;
use PHPUnit\Framework\TestCase;
use Speakeasy\Serializer\Exception\NotAcceptableException;

final class ClosedEnumsTest extends TestCase
{
    public function testAnnotatedResponseEnumsKeepTheirNativeTypes(): void
    {
        self::assertSame('?'.Color::class, (string) (new \ReflectionProperty(Theme::class, 'color'))->getType());
        self::assertSame('?'.HeroWidth::class, (string) (new \ReflectionProperty(Theme::class, 'heroWidth'))->getType());
        self::assertSame('?'.Icon::class, (string) (new \ReflectionProperty(Theme::class, 'icon'))->getType());
        $this->expectException(NotAcceptableException::class);
        JSON::createSerializer()->deserialize('"future"', Color::class, 'json');
    }

    public function testRootEnumKeepsItsPreviousJsonRepresentation(): void
    {
        self::assertSame('{"name":"Red","value":"red"}', JSON::createSerializer()->serialize(Color::Red, 'json'));
    }
}

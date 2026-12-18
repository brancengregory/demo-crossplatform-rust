import com.example.demokit.greet
import com.example.demokit.greeting
import com.example.demokit.increment
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class BindingsTest {
    @Test
    fun greet_crosses_the_boundary() {
        assertEquals("Hello, World!", greet("World"))
    }

    @Test
    fun record_and_counter_cross_the_boundary() {
        val before = greeting("World")
        assertEquals("World", before.name)
        assertEquals("Hello, World!", before.message)
        val after = increment()
        assertTrue(after > before.count)
        assertEquals(after, greeting("World").count)
    }

    @Test
    fun error_crosses_the_boundary() {
        val failure = runCatching { greeting("  ") }.exceptionOrNull()
        assertNotNull(failure)
    }
}

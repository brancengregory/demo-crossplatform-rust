package ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.example.demokit.greeting
import com.example.demokit.increment

@Composable
fun App() {
    val initial = remember { runCatching { greeting("World") }.getOrNull() }
    var message by remember { mutableStateOf(initial?.message ?: "Hello, World!") }
    var count by remember { mutableStateOf(initial?.count ?: 0u) }

    Box(
        modifier =
            Modifier
                .fillMaxSize()
                .background(Color(0xFF101418))
                .padding(24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            BasicText(
                text = message,
                style =
                    TextStyle(
                        color = Color(0xFFF4F7FB),
                        fontSize = 32.sp,
                        fontWeight = FontWeight.SemiBold,
                    ),
            )
            BasicText(
                text = "Count: $count",
                style =
                    TextStyle(
                        color = Color(0xFFA9B4C2),
                        fontSize = 20.sp,
                    ),
            )
            Box(
                modifier =
                    Modifier
                        .clip(RoundedCornerShape(12.dp))
                        .background(Color(0xFF2F81F7))
                        .clickable { count = runCatching { increment() }.getOrElse { count } }
                        .padding(horizontal = 24.dp, vertical = 12.dp),
            ) {
                BasicText(
                    text = "Increment",
                    style =
                        TextStyle(
                            color = Color.White,
                            fontSize = 16.sp,
                            fontWeight = FontWeight.SemiBold,
                        ),
                )
            }
        }
    }
}

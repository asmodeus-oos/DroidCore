package com.droidcore.agent.data

import androidx.room.Database
import androidx.room.Entity
import androidx.room.PrimaryKey
import androidx.room.RoomDatabase
import androidx.room.Dao
import androidx.room.Insert
import androidx.room.Query
import kotlinx.coroutines.flow.Flow

@Entity
data class EventLog(
    @PrimaryKey val id: Long = 0,
    val type: String,
    val detail: String,
    val timestamp: Long
)

@Database(entities = [EventLog::class], version = 1, exportSchema = false)
abstract class AgentDatabase : RoomDatabase() {
    abstract fun eventDao(): EventDao
}

@Dao
interface EventDao {
    @Insert
    suspend fun insert(e: EventLog)

    @Query("SELECT * FROM EventLog ORDER BY timestamp DESC LIMIT 100")
    fun recent(): Flow<List<EventLog>>
}

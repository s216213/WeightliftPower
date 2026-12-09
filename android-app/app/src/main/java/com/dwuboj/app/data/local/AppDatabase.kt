package com.dwuboj.app.data.local

import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.RoomDatabase
import androidx.room.TypeConverter
import androidx.room.TypeConverters
import com.dwuboj.app.data.model.SetDone
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

// ---------------------------------------------------------------------------
// Room: cache offline. Plan dnia + logi zapisują się lokalnie ZANIM trafią
// do sieci — trening bez internetu nie przepada, a WorkManager dosyla go
// przy pierwszym połączeniu (zob. SyncWorker).
// ---------------------------------------------------------------------------

@Entity(tableName = "cached_plans")
data class CachedPlanEntity(
    @PrimaryKey val date: String, // "yyyy-MM-dd" — dziś albo jutro
    val planJson: String, // serializowany TrainingPlan
    val hasPlan: Boolean,
    val cachedAtMillis: Long,
)

@Entity(tableName = "pending_logs")
data class PendingLogEntity(
    @PrimaryKey(autoGenerate = true) val localId: Long = 0,
    val planItemId: String,
    val date: String,
    val setsJson: String, // serializowana lista SetDone
    val createdAtMillis: Long,
)

@Entity(tableName = "cached_records")
data class CachedRecordEntity(
    @PrimaryKey val id: String,
    val exerciseName: String?,
    val loadKg: Double,
    val date: String,
    val source: String,
    val verifiedByCoach: Boolean,
)

class SetDoneConverters {
    private val json = Json { ignoreUnknownKeys = true }
    @TypeConverter fun setsToString(v: List<SetDone>): String = json.encodeToString(v)
    @TypeConverter fun stringToSets(v: String): List<SetDone> = json.decodeFromString(v)
}

@Dao
interface PlanDao {
    @Query("SELECT * FROM cached_plans WHERE date = :date LIMIT 1")
    suspend fun getPlan(date: String): CachedPlanEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putPlan(plan: CachedPlanEntity)

    @Query("DELETE FROM cached_plans WHERE date < :before")
    suspend fun pruneOlderThan(before: String)
}

@Dao
interface PendingLogDao {
    @Query("SELECT * FROM pending_logs ORDER BY createdAtMillis ASC")
    suspend fun allPending(): List<PendingLogEntity>

    @Insert suspend fun insert(log: PendingLogEntity): Long

    @Query("DELETE FROM pending_logs WHERE localId = :localId")
    suspend fun delete(localId: Long)
}

@Dao
interface RecordDao {
    @Query("SELECT * FROM cached_records ORDER BY loadKg DESC")
    suspend fun all(): List<CachedRecordEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putAll(records: List<CachedRecordEntity>)

    @Query("DELETE FROM cached_records")
    suspend fun clear()
}

@Database(
    entities = [CachedPlanEntity::class, PendingLogEntity::class, CachedRecordEntity::class],
    version = 1,
    exportSchema = false,
)
@TypeConverters(SetDoneConverters::class)
abstract class AppDatabase : RoomDatabase() {
    abstract fun planDao(): PlanDao
    abstract fun pendingLogDao(): PendingLogDao
    abstract fun recordDao(): RecordDao
}

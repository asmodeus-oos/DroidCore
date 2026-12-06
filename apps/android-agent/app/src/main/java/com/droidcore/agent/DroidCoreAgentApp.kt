package com.droidcore.agent

import android.app.Application
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import com.droidcore.agent.data.AgentDatabase
import com.droidcore.agent.logging.Logger
import com.droidcore.agent.workers.HealthWorker
import java.util.concurrent.TimeUnit

class DroidCoreAgentApp : Application() {
    val database by lazy {
        androidx.room.Room.databaseBuilder(this, AgentDatabase::class.java, "agent.db").build()
    }

    override fun onCreate() {
        super.onCreate()
        Logger.i("Agent starting")
        KeystoreHelper.ensureKey()
        KeystoreHelper.ensureIdentityKey()
        val work = PeriodicWorkRequestBuilder<HealthWorker>(15, TimeUnit.MINUTES).build()
        WorkManager.getInstance(this).enqueueUniquePeriodicWork(
            "health", ExistingPeriodicWorkPolicy.KEEP, work
        )
    }
}

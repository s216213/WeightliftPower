package com.dwuboj.app.di

import android.content.Context
import androidx.room.Room
import androidx.work.WorkManager
import com.dwuboj.app.data.api.ApiService
import com.dwuboj.app.data.api.AuthInterceptor
import com.dwuboj.app.data.api.RetrofitClient
import com.dwuboj.app.data.api.TokenManager
import com.dwuboj.app.data.local.AppDatabase
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object AppModule {

    @Provides @Singleton
    fun provideTokenManager(@ApplicationContext context: Context): TokenManager = TokenManager(context)

    @Provides @Singleton
    fun provideAuthInterceptor(tokens: TokenManager): AuthInterceptor = AuthInterceptor(tokens)

    @Provides @Singleton
    fun provideRetrofitClient(interceptor: AuthInterceptor): RetrofitClient = RetrofitClient(interceptor)

    @Provides @Singleton
    fun provideApiService(client: RetrofitClient): ApiService = client.api

    @Provides @Singleton
    fun provideDatabase(@ApplicationContext context: Context): AppDatabase =
        Room.databaseBuilder(context, AppDatabase::class.java, "dwuboj.db")
            .fallbackToDestructiveMigration() // MVP: schemat v1, migracje dodamy przy v2
            .build()

    @Provides @Singleton
    fun provideWorkManager(@ApplicationContext context: Context): WorkManager = WorkManager.getInstance(context)
}

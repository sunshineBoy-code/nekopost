package com.progresstown.idea

import com.intellij.build.BuildProgressListener
import com.intellij.build.BuildViewManager
import com.intellij.build.events.FailureResult
import com.intellij.build.events.FinishBuildEvent
import com.intellij.build.events.ProgressBuildEvent
import com.intellij.build.events.StartBuildEvent
import com.intellij.execution.ExecutionListener
import com.intellij.execution.ExecutionManager
import com.intellij.execution.process.ProcessHandler
import com.intellij.execution.runners.ExecutionEnvironment
import com.intellij.openapi.Disposable
import com.intellij.openapi.externalSystem.model.task.ExternalSystemTaskId
import com.intellij.openapi.externalSystem.model.task.ExternalSystemTaskNotificationEvent
import com.intellij.openapi.externalSystem.model.task.ExternalSystemTaskNotificationListener
import com.intellij.openapi.externalSystem.model.task.ExternalSystemTaskType
import com.intellij.openapi.externalSystem.service.notification.ExternalSystemProgressNotificationManager
import com.intellij.openapi.project.DumbService
import com.intellij.openapi.project.Project
import com.intellij.openapi.startup.ProjectActivity
import com.intellij.openapi.util.Disposer
import com.intellij.util.concurrency.AppExecutorUtil
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit

class ProgressTownStartupActivity : ProjectActivity {
    override suspend fun execute(project: Project) {
        val projectName = project.name
        val disposable = Disposable {}
        Disposer.register(project, disposable)

        // 1. Periodic heartbeat so Progress Town shows IDEA online status
        ProgressTownClient.sendHeartbeat(projectName)
        val heartbeatFuture = AppExecutorUtil.getAppScheduledExecutorService().scheduleWithFixedDelay(
            { if (!project.isDisposed) ProgressTownClient.sendHeartbeat(projectName) },
            30,
            30,
            TimeUnit.SECONDS,
        )
        Disposer.register(disposable) { heartbeatFuture.cancel(false) }

        val bus = project.messageBus.connect(disposable)

        // 2. Project Indexing (Dumb Mode)
        val indexTaskId = "idea:index:$projectName"
        if (DumbService.isDumb(project)) {
            ProgressTownClient.postTask(
                id = indexTaskId,
                category = "index",
                project = projectName,
                title = "建立项目索引",
                detail = "Indexing project files...",
                status = "running",
                startedAt = nowSec(),
            )
        }
        bus.subscribe(
            DumbService.DUMB_MODE,
            object : DumbService.DumbModeListener {
                override fun enteredDumbMode() {
                    ProgressTownClient.postTask(
                        id = indexTaskId,
                        category = "index",
                        project = projectName,
                        title = "建立项目索引",
                        detail = "Indexing project files...",
                        status = "running",
                        startedAt = nowSec(),
                    )
                }

                override fun exitDumbMode() {
                    ProgressTownClient.postTask(
                        id = indexTaskId,
                        category = "index",
                        project = projectName,
                        title = "建立项目索引",
                        detail = "索引就绪",
                        status = "done",
                        progress = 100.0,
                    )
                }
            },
        )

        // 3. Build / Compile progress via BuildViewManager
        val buildTitles = ConcurrentHashMap<Any, String>()
        val buildViewManager = project.getService(BuildViewManager::class.java)
        buildViewManager?.addListener(
            BuildProgressListener { buildId, event ->
                val taskId = "idea:build:$projectName:$buildId"
                when (event) {
                    is StartBuildEvent -> {
                        val title = event.buildDescriptor.title.ifBlank { "编译构建" }
                        buildTitles[buildId] = title
                        ProgressTownClient.postTask(
                            id = taskId,
                            category = classifyTitle(title, "build"),
                            project = projectName,
                            title = title,
                            detail = event.message,
                            status = "running",
                            startedAt = nowSec(),
                        )
                    }

                    is ProgressBuildEvent -> {
                        val title = buildTitles[buildId] ?: "编译构建"
                        val pct = if (event.total > 0 && event.progress >= 0) {
                            (event.progress.toDouble() / event.total.toDouble()) * 100.0
                        } else {
                            null
                        }
                        ProgressTownClient.postTask(
                            id = taskId,
                            category = classifyTitle(title, "build"),
                            project = projectName,
                            title = title,
                            detail = event.message,
                            status = "running",
                            progress = pct,
                        )
                    }

                    is FinishBuildEvent -> {
                        val title = buildTitles.remove(buildId) ?: "编译构建"
                        val failed = event.result is FailureResult
                        ProgressTownClient.postTask(
                            id = taskId,
                            category = classifyTitle(title, "build"),
                            project = projectName,
                            title = title,
                            detail = event.message,
                            status = if (failed) "failed" else "done",
                            progress = if (failed) null else 100.0,
                        )
                    }
                }
            },
            disposable,
        )

        // 4. Maven / Gradle External System Sync & Tasks
        val extManager = ExternalSystemProgressNotificationManager.getInstance()
        val extListener = object : ExternalSystemTaskNotificationListener {
            override fun onStart(id: ExternalSystemTaskId, workingDir: String?) {
                if (id.findProject() != project) return
                val (cat, title) = describeExternalTask(id)
                ProgressTownClient.postTask(
                    id = "idea:ext:${id.id}",
                    category = cat,
                    project = projectName,
                    title = title,
                    status = "running",
                    startedAt = nowSec(),
                )
            }

            override fun onStatusChange(event: ExternalSystemTaskNotificationEvent) {
                if (event.id.findProject() != project) return
                val (cat, title) = describeExternalTask(event.id)
                ProgressTownClient.postTask(
                    id = "idea:ext:${event.id.id}",
                    category = cat,
                    project = projectName,
                    title = title,
                    detail = event.description,
                    status = "running",
                )
            }

            override fun onSuccess(id: ExternalSystemTaskId) {
                if (id.findProject() != project) return
                val (cat, title) = describeExternalTask(id)
                ProgressTownClient.postTask(
                    id = "idea:ext:${id.id}",
                    category = cat,
                    project = projectName,
                    title = title,
                    detail = "已完成",
                    status = "done",
                    progress = 100.0,
                )
            }

            override fun onFailure(id: ExternalSystemTaskId, e: Exception) {
                if (id.findProject() != project) return
                val (cat, title) = describeExternalTask(id)
                ProgressTownClient.postTask(
                    id = "idea:ext:${id.id}",
                    category = cat,
                    project = projectName,
                    title = title,
                    detail = e.message ?: "执行失败",
                    status = "failed",
                )
            }

            override fun onCancel(id: ExternalSystemTaskId) {
                if (id.findProject() != project) return
                val (cat, title) = describeExternalTask(id)
                ProgressTownClient.postTask(
                    id = "idea:ext:${id.id}",
                    category = cat,
                    project = projectName,
                    title = title,
                    detail = "已取消",
                    status = "failed",
                )
            }
        }
        extManager.addNotificationListener(extListener, disposable)

        // 5. Run / Test configurations (JUnit, TestNG, Gradle/Maven test runs)
        bus.subscribe(
            ExecutionManager.EXECUTION_TOPIC,
            object : ExecutionListener {
                override fun processStarted(
                    executorId: String,
                    env: ExecutionEnvironment,
                    handler: ProcessHandler,
                ) {
                    val name = env.runProfile.name
                    val cat = classifyTitle(name, "run")
                    // Focus on test / build / deps runs to avoid tracking long-lived dev servers
                    if (cat == "run") return
                    ProgressTownClient.postTask(
                        id = "idea:exec:$projectName:${env.executionId}",
                        category = cat,
                        project = projectName,
                        title = name,
                        detail = "Running ($executorId)",
                        status = "running",
                        startedAt = nowSec(),
                    )
                }

                override fun processTerminated(
                    executorId: String,
                    env: ExecutionEnvironment,
                    handler: ProcessHandler,
                    exitCode: Int,
                ) {
                    val name = env.runProfile.name
                    val cat = classifyTitle(name, "run")
                    if (cat == "run") return
                    val ok = exitCode == 0
                    ProgressTownClient.postTask(
                        id = "idea:exec:$projectName:${env.executionId}",
                        category = cat,
                        project = projectName,
                        title = name,
                        detail = if (ok) "通过" else "退出码 $exitCode",
                        status = if (ok) "done" else "failed",
                        progress = if (ok) 100.0 else null,
                    )
                }
            },
        )
    }

    private fun describeExternalTask(id: ExternalSystemTaskId): Pair<String, String> {
        val sys = id.projectSystemId.readableName
        return when (id.type) {
            ExternalSystemTaskType.RESOLVE_PROJECT,
            ExternalSystemTaskType.REFRESH_TASKS_LIST -> "deps" to "$sys 依赖同步"
            ExternalSystemTaskType.EXECUTE_TASK -> "build" to "$sys 任务执行"
            else -> "run" to "$sys 后台任务"
        }
    }

    private fun classifyTitle(title: String, defaultCat: String): String {
        val lower = title.lowercase()
        return when {
            listOf("test", "junit", "testng", "spec", "pytest").any { lower.contains(it) } -> "test"
            listOf("sync", "resolve", "install", "download", "deps").any { lower.contains(it) } -> "deps"
            listOf("index", "inspect", "lint", "analyze").any { lower.contains(it) } -> "index"
            listOf("build", "compile", "package", "assemble", "clean").any { lower.contains(it) } -> "build"
            else -> defaultCat
        }
    }

    private fun nowSec(): Long = System.currentTimeMillis() / 1000L
}

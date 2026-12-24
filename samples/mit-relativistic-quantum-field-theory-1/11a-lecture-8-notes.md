<!-- pdf2md:added -->
[← Lecture 7 Notes](10a-lecture-7-notes.md) · [Contents](00-contents.md) · [Lecture 8: transcript](11-lecture-8-path-integral-formalism-for-non-relativistic-quantum-mechanics.md) · [Lecture 9 Notes →](12a-lecture-9-notes.md)

---

# Lecture 8 Notes

<sup>Lecture 8 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=qwIoCu7vwLQ), the text between them is rewritten from the [transcript](11-lecture-8-path-integral-formalism-for-non-relativistic-quantum-mechanics.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-8-mar-3-2023"></a>Lecture 8 (Mar. 3, 2023)

_Outline of strategies for computing correlation functions in perturbation theory, path integral formalism for non-relativistic quantum mechanics: its derivation and some basic results, Gaussian path integrals._

<a id="s-8-1"></a>

## 8.1 Recap: The S-Matrix and Correlation Functions

<sup>[▶ 0:11](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=11s)</sup>

Last time we started to talk about interacting theories. The simplest interacting theory has the Lagrangian density

<a id="eq-8.1"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} - \frac{\lambda}{4 !} \phi^{4} . \qquad \text{(8.1)}
```

We use it as our example to illustrate how particles with interactions are treated. Once we understand how to do one theory, we essentially know how to do all of them.

A key observable when we talk about interactions is the **S-matrix**,

<a id="eq-8.2"></a>

```math
\begin{aligned} S_{\beta \alpha} &= \langle \beta | U ( + \infty , - \infty ) | \alpha \rangle \\ &= \langle \beta , + \infty | \alpha , - \infty \rangle \\ &= \delta_{\beta \alpha} + i T_{\beta \alpha} . \end{aligned} \qquad \text{(8.2)}
```

We start with an initial state $`\alpha`$ of particles which, as $`t \to - \infty`$, are widely separated, so that they can be treated as a collection of free particles. As time evolves they come together and scatter, and in the far future they separate again into the final state $`\beta`$. $`S_{\beta \alpha}`$ is the transition amplitude between the two. The first line is written in the Schrödinger picture, the second in the Heisenberg picture. In the third line we have separated off the identity part $`\delta_{\beta \alpha}`$; the remainder $`i T_{\beta \alpha}`$ captures the effect of the interactions.

We always consider theories that are invariant under translations in space and in time, so energy and momentum are conserved, and $`i T_{\beta \alpha}`$ always contains a factor that expresses this:

<a id="eq-8.3"></a>

```math
i T_{\beta \alpha} = i ( 2 \pi )^{4} \delta^{( 4 )} ( p_{\alpha} - p_{\beta} ) \, M_{\alpha \to \beta} . \qquad \text{(8.3)}
```

Here $`p_{\alpha}`$ is the total initial momentum and $`p_{\beta}`$ the total final momentum (the full four-momenta, with the indices suppressed). The delta function is purely kinematic. The physical part is $`M_{\alpha \to \beta}`$, the **scattering amplitude**. Some version of it can be measured in experiments, so our goal is to be able to calculate it and compare. (The S-matrix has various other properties, discussed last time, which are not repeated here.)

One of the key points of last time was the **LSZ theorem**: $`M_{\alpha \to \beta}`$ can be obtained from the correlation function

<a id="eq-8.4"></a>

```math
\langle \Omega | \, T \big( \phi ( x_{1} ) \cdots \phi ( x_{n} ) \big) | \Omega \rangle , \qquad \text{(8.4)}
```

where $`| \Omega \rangle`$ is the vacuum of the interacting theory and $`T`$ denotes time ordering: whichever operator has the larger time stands further to the left. The number $`n`$ is the total number of particles in the initial and final states together: for $`2 \to 2`$ scattering $`n = 4`$, and if two particles scatter into three, $`n = 5`$. Later we will discuss in more detail how $`M_{\alpha \to \beta}`$ is obtained from [(8.4)](#eq-8.4). For the moment it is enough to know that the scattering amplitude can be extracted from this quantity. Our goal is therefore to calculate [(8.4)](#eq-8.4), which is called a **time-ordered correlation function**; once we can do that, we can calculate scattering amplitudes and compare with experiments.

<a id="s-8-2"></a>

## 8.2 Computation of Correlation Functions Using Perturbation Theory

<sup>[▶ 7:30](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=450s)</sup>

As mentioned last time, the theory [(8.1)](#eq-8.1) cannot be solved exactly. The only way we can treat it is to take $`\lambda`$ small, treat the $`\phi^{4}`$ term as a small perturbation, and expand all physical quantities in power series in $`\lambda`$. This procedure is called **perturbation theory**.

**8.2.1 Naive Perturbation Theory**

<sup>[▶ 8:28](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=508s)</sup>

In principle we already know how to calculate [(8.4)](#eq-8.4) from a quantum mechanics course such as 8.06, of which perturbation theory is a big part. We will do something more clever, but let us first outline how one would treat the problem equipped only with that knowledge. We call this the naive perturbation theory.

The equation of motion of [(8.1)](#eq-8.1) is

<a id="eq-8.5"></a>

```math
( \partial^{2} - m^{2} ) \phi = \frac{\lambda}{6} \phi^{3} . \qquad \text{(8.5)}
```

We cannot solve this equation exactly, but we can solve it perturbatively in $`\lambda`$. We expand $`\phi`$ in a power series in the small number $`\lambda`$,

<a id="eq-8.6"></a>

```math
\phi = \phi_{0} + \lambda \phi_{1} + \lambda^{2} \phi_{2} + \cdots , \qquad \text{(8.6)}
```

insert the series into [(8.5)](#eq-8.5), and equate the two sides at each power of $`\lambda`$:

<a id="eq-8.7"></a>

```math
\begin{aligned} ( \partial^{2} - m^{2} ) \phi_{0} &= 0 , \\ ( \partial^{2} - m^{2} ) \phi_{1} &= \frac{1}{6} \phi_{0}^{3} , \\ &\;\; \vdots \end{aligned} \qquad \text{(8.7)}
```

The zeroth-order equation is our previous free field equation, which we know how to solve. Once we have $`\phi_{0}`$, we insert it into the first-order equation, which is then a linear equation for $`\phi_{1}`$, and we can solve it. Similarly we can solve for $`\phi_{2}`$, and so on. Order by order, all the equations are linear: $`\phi_{1}`$ and all the higher orders can be solved in terms of $`\phi_{0}`$.

Classically, this gives a solution. Quantum mechanically, as we said, we treat all of these as operator equations, and solve for $`\phi`$ perturbatively as a quantum operator.

Similarly, we can find the vacuum of the interacting theory in perturbation theory. We expand

<a id="eq-8.8"></a>

```math
| \Omega \rangle = | 0 \rangle + \lambda | \psi_{1} \rangle + \lambda^{2} | \psi_{2} \rangle + \cdots . \qquad \text{(8.8)}
```

At zeroth order we have the vacuum $`| 0 \rangle`$ of the free theory. The corrections come from the interaction: because of $`\lambda`$ the Hamiltonian changes, and so the ground state changes too. The higher-order corrections can be worked out with the perturbation theory of 8.06.

Having worked out $`\phi`$ and $`| \Omega \rangle`$, we can work out the correlation function [(8.4)](#eq-8.4), which we call $`G_{n}`$. In this way $`G_{n}`$ can be reduced to a calculation in the free theory: every $`\phi`$ is expressed in terms of $`\phi_{0}`$, and the corrections to the vacuum are obtained from $`\phi_{0}`$ acting on the free vacuum.

Conceptually this is not difficult. But the procedure is actually very complicated. It is what people did in the early days, before the systematic perturbation techniques of quantum field theory were developed; it was not easy, but people did it. The first order is doable, but the calculation quickly becomes very complicated at higher orders. It is worth trying, just to get the sense that this procedure is not easy to carry out. This is why in quantum field theory we need to develop a more sophisticated technique.

**8.2.2 Two Approaches**

<sup>[▶ 15:50](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=950s)</sup>

Eventually people developed something more clever. There are two more sophisticated approaches. In the end they are equivalent, but their derivations are different.

**(1) The interaction picture.** We separate the Lagrangian density, and with it the total Hamiltonian, into a free part and an interacting part,

<a id="eq-8.9"></a>

```math
\mathcal{L} = \mathcal{L}_{0} + \mathcal{L}_{I} , \qquad H = H_{0} + H_{I} , \qquad \text{(8.9)}
```

where $`\mathcal{L}_{0}`$ consists of the first two terms of [(8.1)](#eq-8.1) and $`\mathcal{L}_{I}`$ is the $`\phi^{4}`$ term. We then introduce states $`| \psi_{I} ( t ) \rangle`$ and operators $`O_{I} ( t )`$ in the interaction picture. They are related to the states and operators of the Schrödinger picture, denoted by the subscript $`S`$, by

<a id="eq-8.10"></a>

```math
| \psi_{I} ( t ) \rangle \equiv e^{i H_{0} t} | \psi_{S} ( t ) \rangle , \qquad O_{I} ( t ) = e^{i H_{0} t} \, O_{S} \, e^{- i H_{0} t} . \qquad \text{(8.10)}
```

In the Schrödinger picture, $`| \psi_{S} ( t ) \rangle`$ evolves with the full Hamiltonian and the operators do not evolve. The interaction picture is related to it by the (conjugate of the) evolution operator of the free Hamiltonian. So in the interaction picture the states still evolve in a complicated way, but the operators evolve very simply: their evolution is controlled by the free Hamiltonian alone.

With some manipulation, the interaction picture allows one to design a more clever way of doing perturbation theory. We will not go through it here. You should read Peskin and Schroeder, section 4.2, where it is discussed in detail.

**(2) Path integrals.** In the lecturer's own opinion, path integrals have many advantages over the interaction picture. With the interaction picture one gets the feeling of doing some very clever tricks without knowing why one wants to do them; one gets nice formulas, but it feels a little like magic. The path integral treatment is automatic: it is straightforward, one does not have to think, everything just follows from the path integral. It is much easier to generalize, and it is physically intuitive, whereas too much fancy mathematics can obscure the physical picture. It is important to know the interaction picture, but there is no time to cover both, so in class we describe the path integral approach.

From the questions: why do both the state and the operator in [(8.10)](#eq-8.10) involve $`H_{0}`$? By design; they are simply defined this way. It turns out that the quantities defined in this way are convenient for doing perturbation theory. This is the bit of magic: one has to introduce these rather unintuitive quantities, which then turn out to be quite simple in perturbation theory.

<a id="s-8-3"></a>

## 8.3 Path Integrals in Non-Relativistic Quantum Mechanics

<sup>[▶ 22:45](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=1365s)</sup>

(On the board this part is headed "3.2 Path integrals".)

The path integral is an alternative way to formulate quantum mechanics. It is equivalent to the standard ways of thinking about quantum mechanics, the Schrödinger equation or the Heisenberg equations. For non-relativistic quantum mechanics the path integral gives a better conceptual way to think about the theory, but for calculations it often does not offer any advantage; it is still much easier to solve the Schrödinger equation. This is why textbooks for undergraduate quantum mechanics do not use it. For quantum field theory it becomes much more useful.

We first review the story for non-relativistic quantum mechanics. Once this is understood, the generalization to field theory is immediate.

**8.3.1 The Propagator**

<sup>[▶ 24:13](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=1453s)</sup>

We use the most familiar example, a single particle in one dimension,

<a id="eq-8.11"></a>

```math
H = \frac{p^{2}}{2 m} + V ( x ) . \qquad \text{(8.11)}
```

Once we understand this example, we understand essentially everything.

In quantum mechanics one usually starts with the Schrödinger equation. The path integral starts with a different object. The object that is most convenient to treat with the path integral is the propagator that we discussed before,

<a id="eq-8.12"></a>

```math
K ( x , t ; x' , t' ) \equiv \langle x , t | x' , t' \rangle = \langle x | \, e^{- i H ( t - t' )} | x' \rangle . \qquad \text{(8.12)}
```

The first expression is its definition in the Heisenberg picture: it is the transition amplitude from a position eigenstate at $`x'`$ at time $`t'`$ to a position eigenstate at $`x`$ at time $`t`$. The second is the same thing in the Schrödinger picture: we start with the position eigenstate $`| x' \rangle`$, evolve it for the time $`t - t'`$, and take the overlap with $`| x \rangle`$.

As mentioned before, knowing this object is equivalent to having solved the Schrödinger equation. If we know the wave function at time $`t'`$, then by integrating it against $`K`$ we get the wave function at time $`t`$:

<a id="eq-8.13"></a>

```math
\psi ( t , x ) = \int dx' \, K ( x , t ; x' , t' ) \, \psi ( t' , x' ) . \qquad \text{(8.13)}
```

So knowing $`K`$ is equivalent to solving the system. We now describe a way to compute it.

**8.3.2 Dividing the Time Interval**

<sup>[▶ 27:39](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=1659s)</sup>

We use a trick. Draw the time axis from $`t'`$ to $`t`$, and divide this interval into $`N`$ segments. The division points are labeled $`0 , 1 , 2 , \ldots , N`$, with

<a id="eq-8.14"></a>

```math
t_{0} = t' , \qquad t_{N} = t , \qquad \Delta t = \frac{t - t'}{N} \to 0 . \qquad \text{(8.14)}
```

$`\Delta t`$ is the width of each segment. We take $`N \to \infty`$, so that the number of segments is infinite and each of them is infinitesimal.

The reason for doing this is that we can now write the evolution operator as $`N`$ factors,

<a id="eq-8.15"></a>

```math
e^{- i H ( t - t' )} = \left( e^{- i H \Delta t} \right)^{N} , \qquad \text{(8.15)}
```

so that the propagator is

<a id="eq-8.16"></a>

```math
\langle x | \, e^{- i H \Delta t} \, e^{- i H \Delta t} \cdots e^{- i H \Delta t} \, | x' \rangle . \qquad \text{(8.16)}
```

Between each two neighbouring factors, that is, at each intermediate time $`t_{i}`$, we insert a complete set of position eigenstates,

<a id="eq-8.17"></a>

```math
\int dx_{i} \, | x_{i} \rangle \langle x_{i} | = 1 . \qquad \text{(8.17)}
```

Then

<a id="eq-8.18"></a>

```math
K = \int dx_{1} \cdots dx_{N - 1} \, \langle x | \, e^{- i H \Delta t} | x_{N - 1} \rangle \cdots \langle x_{1} | \, e^{- i H \Delta t} | x' \rangle . \qquad \text{(8.18)}
```

The purpose of doing so is that each of the factors can be calculated explicitly. Every factor has the form

<a id="eq-8.19"></a>

```math
\langle x_{i + 1} | \, e^{- i H \Delta t} | x_{i} \rangle \qquad \text{(8.19)}
```

for some value of $`i`$ from $`0`$ to $`N - 1`$.

The full object [(8.12)](#eq-8.12) is very hard to compute: there is the potential, and in general we do not know how to compute the exponential of $`H`$ for a finite time. The trick is that once the evolution is separated into infinitesimal steps, we can calculate the infinitesimal step; and once we can calculate the infinitesimal step, we just put the steps together to get the whole thing. That is the basic idea.

**8.3.3 The Infinitesimal Step**

<sup>[▶ 33:29](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=2009s)</sup>

The computation of [(8.19)](#eq-8.19) contains two elements.

**(1)** Remember that $`H`$ is an operator; we now put hats to emphasize what is an operator. Because $`\Delta t`$ is small and goes to zero, to leading order in $`\Delta t`$ we can separate the exponential:

<a id="eq-8.20"></a>

```math
e^{- i \hat{H} \Delta t} = e^{- i \Delta t \left( \frac{\hat{p}^{2}}{2 m} + V ( \hat{x} ) \right)} \approx e^{- i \Delta t \frac{\hat{p}^{2}}{2 m}} \, e^{- i \Delta t \, V ( \hat{x} )} \left( 1 + \mathcal{O} ( \Delta t^{2} ) \right) . \qquad \text{(8.20)}
```

The only corrections are of order $`\Delta t^{2}`$. This is easily seen from the Baker–Campbell–Hausdorff formula,

<a id="eq-8.21"></a>

```math
e^{A + B} = e^{A} \, e^{B} \, e^{- \frac{1}{2} [ A , B ] + \cdots} , \qquad \text{(8.21)}
```

where the dots stand for more commutators. Here $`A`$ and $`B`$ are each proportional to $`\Delta t`$, and the last factor involves at least the product of $`A`$ and $`B`$, so it is of higher order, $`\Delta t^{2}`$.

This is one of the key reasons for separating the evolution into individual steps. For a finite time $`t`$ we cannot factorize the exponential, because $`\hat{p}`$ and $`\hat{x}`$ do not commute; it is very complicated. But for $`\Delta t`$ we can.

**(2)** We insert the factorized form into [(8.19)](#eq-8.19). The result is

<a id="eq-8.22"></a>

```math
\langle x_{i + 1} | \, e^{- i \Delta t \frac{\hat{p}^{2}}{2 m}} \, e^{- i \Delta t \, V ( \hat{x} )} | x_{i} \rangle = \sqrt{\frac{m}{2 \pi i \Delta t}} \, \exp \left[ \frac{i m}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} \Delta t - i \Delta t \, V ( x_{i} ) \right] . \qquad \text{(8.22)}
```

On the left, $`x_{i}`$ and $`x_{i + 1}`$ are just eigenvalues, without hats; $`\hat{p}`$ and $`\hat{x}`$ are operators. With the factorized form this is readily computable with standard techniques: it is an elementary exercise in quantum mechanics, a two-line calculation, left for [problem set 5](47-problem-set-5.md).

> [!NOTE]
> **Note by Claude.** The two lines, which are problem 1(a) of [problem set 5](47-problem-set-5.md): $`V ( \hat{x} )`$ acts on its eigenstate $`| x_{i} \rangle`$ and gives the number $`e^{- i \Delta t \, V ( x_{i} )}`$. For the other factor one inserts a complete set of momentum eigenstates, $`\int \frac{dp}{2 \pi} | p \rangle \langle p | = 1`$ with $`\langle x | p \rangle = e^{i p x}`$, so that $`\langle x_{i + 1} | e^{- i \Delta t \, \hat{p}^{2} / 2 m} | x_{i} \rangle = \int \frac{dp}{2 \pi} \exp \left[ - i \Delta t \frac{p^{2}}{2 m} + i p ( x_{i + 1} - x_{i} ) \right]`$. This is a Gaussian integral over $`p`$, and it gives $`\sqrt{\frac{m}{2 \pi i \Delta t}} \exp \left[ \frac{i m ( x_{i + 1} - x_{i} )^{2}}{2 \Delta t} \right]`$. If the integrals over $`p`$ are kept instead of being carried out, one arrives at the Hamiltonian form [(8.30)](#eq-8.30).

**8.3.4 The Lagrangian**

<sup>[▶ 38:45](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=2325s)</sup>

Now we have to use a little bit of imagination. On the time axis, at each time $`t_{i}`$ we have inserted an $`x_{i}`$: $`x_{1}`$ at $`t_{1}`$, and so on. In the end we have to integrate over all possible values of the $`x_{i}`$. But each particular set of values $`x_{1} , x_{2} , \ldots , x_{N - 1}`$ can be viewed as a function of $`t`$ evaluated at these points: consider a function $`x ( t )`$ such that

<a id="eq-8.23"></a>

```math
x ( t_{i} ) = x_{i} . \qquad \text{(8.23)}
```

Thinking this way, the exponent of [(8.22)](#eq-8.22) becomes a very familiar object: the Lagrangian. The ratio $`( x_{i + 1} - x_{i} ) / \Delta t`$ is just like the time derivative, so the first term is like $`\tfrac{1}{2} m \dot{x}^{2}`$ times $`i \Delta t`$, and the second is $`V`$ times $`i \Delta t`$. With the same prefactor, [(8.22)](#eq-8.22) is therefore

<a id="eq-8.24"></a>

```math
\langle x_{i + 1} | \, e^{- i \hat{H} \Delta t} | x_{i} \rangle = \sqrt{\frac{m}{2 \pi i \Delta t}} \, \exp \left[ i \Delta t \, L ( x , \dot{x} ) \Big|_{t_{i}} \right] , \qquad \text{(8.24)}
```

where

<a id="eq-8.25"></a>

```math
L = \frac{1}{2} m \dot{x}^{2} - V ( x ) \qquad \text{(8.25)}
```

is the Lagrangian, with everything evaluated at $`t_{i}`$ ($`x_{i}`$ is the value of $`x`$ at $`t_{i}`$).

Now we can write down the full $`K`$. Each of the $`N`$ factors gives a square root, and the product of the exponentials is the exponential of the sum:

<a id="eq-8.26"></a>

```math
K = \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\frac{N}{2}} \int dx_{1} \cdots dx_{N - 1} \, \exp \left[ i \Delta t \sum_{i = 0}^{N - 1} L ( x , \dot{x} ) \Big|_{t_{i}} \right] . \qquad \text{(8.26)}
```

We take $`N \to \infty`$ because we take $`\Delta t \to 0`$.

> [!NOTE]
> **Note by Claude.** In [(8.26)](#eq-8.26) the board has $`L ( x , x' )`$, a slip of the chalk for the $`L ( x , \dot{x} )`$ of [(8.24)](#eq-8.24). Written out, the summand is $`L ( x , \dot{x} ) |_{t_{i}} = \frac{m}{2} \left( \frac{x_{i + 1} - x_{i}}{\Delta t} \right)^{2} - V ( x_{i} )`$ with $`x_{0} = x'`$ and $`x_{N} = x`$; this is how the formula is given in [problem set 5](47-problem-set-5.md), equation (2).

**8.3.5 The Path Integral**

<sup>[▶ 44:08](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=2648s)</sup>

The sum in the exponent of [(8.26)](#eq-8.26) is essentially the discrete version of the integral of $`L`$ over time. So we can write

<a id="eq-8.27"></a>

```math
K = \int_{x ( t' ) = x'}^{x ( t ) = x} D x ( t ) \, \exp \left[ i \int_{t'}^{t} dt'' \, L ( x , \dot{x} ) \right] . \qquad \text{(8.27)}
```

We still have the whole bunch of complicated things in front, the prefactor and the integrals in the limit $`N \to \infty`$. When one has something complicated, there is an unfailing trick in physics: rename it into something simple. We just call the whole thing $`D x ( t )`$,

<a id="eq-8.28"></a>

```math
\int D x ( t ) \equiv \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\frac{N}{2}} \int dx_{1} \cdots dx_{N - 1} ; \qquad \text{(8.28)}
```

the symbol is just supposed to represent this limit.

The meaning of $`D x ( t )`$ is the following. As mentioned, each particular choice of $`x_{1} , \ldots , x_{N - 1}`$ can be thought of as some function $`x ( t )`$ evaluated at the $`t_{i}`$. Integrating over all possible such values is integrating over all possible such functions. So $`\int D x ( t )`$ means: **integrate over all functions** $`x ( t )`$ satisfying $`x ( t' ) = x'`$ and $`x ( t ) = x`$. The two end points are always fixed; we only integrate in the middle.

This has a very simple physical interpretation. Take $`t`$ and $`x`$ as the axes of a diagram and mark the points $`( x' , t' )`$ and $`( x , t )`$. A function $`x ( t )`$ between them is a path, so integrating over all functions between $`t'`$ and $`t`$ with the end points fixed is the same as **integrating over all paths** between the two points.

![Figure 8.1](images/notes-lec08-fig1.svg)

_Figure 8.1: The propagator is the integral over all paths between_ $`( x' , t' )`$ _and_ $`( x , t )`$ _(board at ▶ 53:35)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 53:35](images/notes-lec08-fig1.png)

</details>

Each path is weighted by the integrand,

<a id="eq-8.29"></a>

```math
e^{i S} , \qquad S = \int_{t'}^{t} dt \, L ( x , \dot{x} ) , \qquad \text{(8.29)}
```

where $`S`$, the time integral of the Lagrangian, is just the action. So the transition amplitude is written as a sum over all possible paths, each weighted by the exponential of $`i`$ times its action. This is called the **path integral**.

This started as a technical trick: computing [(8.12)](#eq-8.12) is complicated, and we could make mathematical progress by dividing the time into small intervals. But having done that, we have obtained something conceptually brand new. Classically, there is one fixed path from $`( x' , t' )`$ to $`( x , t )`$, the one that follows the equation of motion. Quantum mechanically, we sum over all possible paths. That is the quantum uncertainty compared with classical mechanics, and it is physically very intuitive: quantum mechanically, the particle can go anywhere; this is the uncertainty principle.

From the questions:

- Are there constraints on which paths are possible; do they have to be differentiable? To make sense of $`D x ( t )`$ rigorously is not easy and takes a lot of mathematics; we do not go into it. Normally one does not need to worry about the precise mathematical definition of the measure. Mostly we think of the path integral in terms of the conceptual picture, and, as we will see, the technical manipulations often do not need the details of how the measure is defined.
- The paths never come back in time: they go from $`t'`$ to $`t`$ only. In $`x`$, a path can wind around as it wants.

**8.3.6 The Hamiltonian Form**

<sup>[▶ 52:44](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=3164s)</sup>

There is another form of the path integral, a slight variant of [(8.27)](#eq-8.27). It is much less used, but sometimes it is also useful. The same object $`K`$ can be written as

<a id="eq-8.30"></a>

```math
K = \int_{x ( t' ) = x'}^{x ( t ) = x} D x ( t ) \, D p ( t ) \, \exp \left[ i \int_{t'}^{t} dt'' \, ( p \dot{x} - H ) \right] , \qquad \text{(8.30)}
```

with the same boundary conditions. We integrate over all possible paths $`x ( t )`$ as before, but we also integrate over all possible momenta within this time range: $`p ( t )`$ is now just some arbitrary function. The integrand is written in terms of the Hamiltonian $`H`$. For any choice of $`x ( t )`$ and $`p ( t )`$ one can evaluate the exponent, and then one sums over all of them.

This form can be shown in a couple of lines to be equivalent to [(8.27)](#eq-8.27): it is related to the intermediate step in the derivation of [(8.22)](#eq-8.22). It is again left for [problem set 5](47-problem-set-5.md).

<a id="s-8-4"></a>

## 8.4 Example: The Free Particle

<sup>[▶ 55:22](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=3322s)</sup>

How can this method be used to calculate something for a simple system? As said, for non-relativistic quantum mechanics the method is not very efficient, even though it offers a different conceptual picture; one can see this from the example.

We consider the simplest case, a free particle: there is no $`V`$, and

<a id="eq-8.31"></a>

```math
S = \int \frac{1}{2} m \dot{q}^{2} \, dt . \qquad \text{(8.31)}
```

(We now call the coordinate $`q`$.) In this theory we compute the amplitude

<a id="eq-8.32"></a>

```math
Z_{T} = \langle 0 , T | 0 , 0 \rangle . \qquad \text{(8.32)}
```

At time $`0`$ the particle is at $`q = 0`$, and at time $`T`$ it is again at $`q = 0`$: it comes back to the same point. In a diagram with $`t`$ upward and $`q`$ to the right, the initial point and the final point, at $`t = T`$, lie above each other at the same value of $`q`$, and we sum over all paths between them.

**8.4.1 First Method: The Honest Integral**

<sup>[▶ 56:35](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=3395s)</sup>

The expression [(8.27)](#eq-8.27) is only a formal notation for [(8.26)](#eq-8.26). If we really want to calculate the path integral explicitly, we have to go back to that form. Copying it down with $`x_{i}`$ changed to $`q_{i}`$, and with only $`\tfrac{1}{2} m \dot{q}^{2}`$ in the integrand (on the board there is just "$`\lim_{N \to \infty}`$" and an arrow),

<a id="eq-8.33"></a>

```math
Z_{T} = \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\frac{N}{2}} \int dq_{1} \cdots dq_{N - 1} \, \exp \left[ i \Delta t \sum_{i = 0}^{N - 1} \frac{m}{2} \left( \frac{q_{i + 1} - q_{i}}{\Delta t} \right)^{2} \right] . \qquad \text{(8.33)}
```

In principle one can calculate these integrals; this is left as an exercise in [problem set 5](47-problem-set-5.md). One does an infinite number of integrals and finds a very simple final answer,

<a id="eq-8.34"></a>

```math
Z_{T} = \left( \frac{m}{2 \pi i T} \right)^{\frac{1}{2}} . \qquad \text{(8.34)}
```

This recovers the standard answer, which can of course be obtained easily by solving the Schrödinger equation with the standard methods. It is a good exercise to do. But this first method is not very efficient: it would be very annoying to have to go through this limit each time.

**8.4.2 Second Method: A Gaussian Integral**

<sup>[▶ 59:30](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=3570s)</sup>

There is a more abstract method. It is much less mathematically rigorous (it can be made rigorous, but we will not do so), but once one gets used to it, it is much easier to manipulate.

We first look at the action that appears in the path integral in its formal form [(8.27)](#eq-8.27), and rewrite it slightly:

<a id="eq-8.35"></a>

```math
\begin{aligned} S &= \frac{m}{2} \int_{0}^{T} dt \, \dot{q}^{2} \\ &= \frac{m}{2} \int_{0}^{T} dt \; q \, ( - \partial_{t}^{2} ) \, q \\ &= \frac{1}{2} \int_{0}^{T} dt \, dt' \; q ( t ) \left( - m \, \delta ( t - t' ) \, \partial_{t'}^{2} \right) q ( t' ) \\ &= \frac{1}{2} \int dt \, dt' \; q ( t ) \, K ( t , t' ) \, q ( t' ) . \end{aligned} \qquad \text{(8.35)}
```

In the second line we have integrated by parts, so that the derivatives act on only one of the $`q`$'s; this gives a minus sign, and the boundary term is zero because $`q`$ vanishes at the initial and at the final time. In the third line we have introduced a second time $`t'`$ together with a delta function: evaluating the $`t'`$ integral with the delta function gives back the line above. In the last line we have given the object in the middle a name,

<a id="eq-8.36"></a>

```math
K ( t , t' ) \equiv - m \, \delta ( t - t' ) \, \partial_{t'}^{2} . \qquad \text{(8.36)}
```

Now view $`t`$ as an index, a continuous index. Then $`q ( t )`$ is like a vector with $`t`$ as its index, $`q ( t' )`$ is the same vector, and $`K ( t , t' )`$ is a "matrix" between the two vectors: a matrix in the space of the $`q ( t )`$. In this form the path integral is

<a id="eq-8.37"></a>

```math
Z_{T} = \int D q ( t ) \, \exp \left( \frac{i}{2} \int dt \, dt' \; q \cdot K \cdot q \right) , \qquad \text{(8.37)}
```

where for simplicity we suppress the initial and final conditions and use the simplified notation $`q \cdot K \cdot q`$ for the integrand of [(8.35)](#eq-8.35).

This looks like a Gaussian integral. Recall the familiar one-dimensional Gaussian integral,

<a id="eq-8.38"></a>

```math
\int_{- \infty}^{+ \infty} dx \; e^{- \frac{a}{2} x^{2}} = \sqrt{\frac{2 \pi}{a}} , \qquad \text{(8.38)}
```

and its $`n`$-dimensional version (the repeated indices are summed),

<a id="eq-8.39"></a>

```math
\int dx_{1} \cdots dx_{n} \; e^{- \frac{1}{2} x_{m} A_{m n} x_{n}} = \frac{( 2 \pi )^{\frac{n}{2}}}{\sqrt{\det A}} , \qquad \text{(8.39)}
```

where $`\det A`$ is the determinant of the matrix $`A`$. The path integral [(8.37)](#eq-8.37) is just a generalization of this integral, except that the index has become continuous: $`K`$ has two indices $`t`$, $`t'`$ like $`m`$, $`n`$; the $`q ( t )`$ and $`q ( t' )`$ are like $`x_{m}`$ and $`x_{n}`$; and $`K ( t , t' )`$ is like $`A_{m n}`$. It is an ordinary Gaussian integral, but in a space of infinite-dimensional vectors, and not just infinite: uncountably infinite-dimensional, because the index is continuous.

With this realization we can directly write down the answer by generalizing [(8.39)](#eq-8.39):

<a id="eq-8.40"></a>

```math
Z_{T} = \frac{C}{\sqrt{\det K}} , \qquad \text{(8.40)}
```

where $`C`$ is some constant and $`\det K`$ is the determinant of $`K`$ in the space of functions; $`K`$ is a matrix defined on the space of the $`q ( t )`$, which is a space of functions.

The only unfortunate thing is that both $`C`$ and $`\det K`$ are actually divergent. But this does not matter: as we will see later, such a constant does not matter for the physics. As warned before, in quantum field theory we see divergences everywhere, and the key is to recognize which divergences are important and which are not; the unimportant ones one just forgets. We will see later that such a $`C`$ always cancels in physical quantities.

> [!NOTE]
> **Note by Claude.** Two things may confuse here. The kernel $`K ( t , t' )`$ of [(8.36)](#eq-8.36) is not the propagator $`K ( x , t ; x' , t' )`$ of [(8.12)](#eq-8.12); the board uses the same letter for both, and [problem set 5](47-problem-set-5.md) calls the kernel $`A ( t , t' )`$. And the exponent of [(8.37)](#eq-8.37) is $`+ \tfrac{i}{2} \, q \cdot K \cdot q`$, not $`- \tfrac{1}{2} \, x \cdot A \cdot x`$, so that it is $`- i K`$ that takes the place of $`A`$ in [(8.39)](#eq-8.39). The factor $`( - i )^{- 1 / 2}`$ that this gives for every eigenvalue, the $`( 2 \pi )^{n / 2}`$, and the prefactor contained in $`D q ( t )`$, see [(8.28)](#eq-8.28), are all counted in the constant $`C`$.

From the questions:

- The integral over $`t'`$ in [(8.35)](#eq-8.35) has the same range as the one over $`t`$, from $`0`$ to $`T`$. Evaluated with the delta function it goes away, everything becomes a function of $`t`$, and one is back at the second line.
- It does not matter that the first $`q`$ was left as a function of $`t`$ and the second made a function of $`t'`$; one can do it the other way too, and nothing changes.

**8.4.3 The Determinant in the Space of Functions**

<sup>[▶ 1:11:05](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=4265s)</sup>

We still need to say what we mean by the determinant here. For a finite-dimensional matrix there is the standard way to calculate the determinant, a complicated formula in terms of the entries $`a_{11}`$, $`a_{22}`$, and so on. That way does not generalize to a $`K`$ with continuous indices. We must find a way of calculating a determinant that can be applied to such a $`K`$, defined in the space of functions.

We do it as follows. The determinant of $`A`$ is also the product of all the eigenvalues of $`A`$. This way of defining the determinant does generalize; it does not matter how many eigenvalues there are. So we **find all the eigenvalues of** $`K`$ and take their product.

For a matrix $`A_{m n}`$, an eigenvector $`x`$ with eigenvalue $`\lambda`$ satisfies

<a id="eq-8.41"></a>

```math
A_{m n} x_{n} = \lambda x_{m} , \qquad \text{(8.41)}
```

with $`n`$ summed. The analog of $`m`$, $`n`$ is now $`t`$, $`t'`$: the index $`n`$ is replaced by $`t'`$, the sum over $`n`$ by an integral, and the rest is the same. The eigenvalue equation is

<a id="eq-8.42"></a>

```math
\int_{0}^{T} dt' \, K ( t , t' ) \, f_{j} ( t' ) = \lambda_{j} f_{j} ( t ) , \qquad f_{j} ( 0 ) = f_{j} ( T ) = 0 , \qquad \text{(8.42)}
```

where $`j`$ labels the different eigenvalues (on the board the label in this equation is $`i`$; it is changed to $`j`$ for the solution, since $`i`$ is not a fortunate notation here). The eigenfunctions have to satisfy the boundary conditions of the path integral, which runs over paths from $`0`$ to $`0`$.

This is a well-defined mathematical problem, because $`K`$ is just a differential operator, $`\partial_{t}^{2}`$ times a constant. It is very easy to solve, and is left as an exercise. The answer is

<a id="eq-8.43"></a>

```math
f_{j} ( t ) = \sin \frac{\pi j t}{T} , \qquad \lambda_{j} = m \frac{j^{2} \pi^{2}}{T^{2}} , \qquad j = 1 , 2 , \ldots \qquad \text{(8.43)}
```

Even though both indices of $`K`$ are continuous, the eigenvalues are discrete: a discrete infinity, labeled by the integer $`j`$.

The determinant of $`K`$ is then

<a id="eq-8.44"></a>

```math
\det K = \prod_{j = 1}^{\infty} m \frac{j^{2} \pi^{2}}{T^{2}} . \qquad \text{(8.44)}
```

What is this beast? All these constants are multiplied an infinite number of times, and then there is the $`j^{2}`$. The claim, which there is no time to show here, is that once one does things properly, $`C / \sqrt{\det K}`$ of [(8.40)](#eq-8.40) gives back the answer [(8.34)](#eq-8.34). You will work through this in [problem set 5](47-problem-set-5.md).

Even though this second way looks hairy, once one gets used to it, it is much easier than doing all the integrals and taking the limit. And we will see later that most of the time one does not need to calculate the determinant explicitly at all. The path integral framework provides a platform for doing a lot of things without actually evaluating it. That is the most important thing about the path integral: it is often not about how one evaluates it.

<a id="s-8-5"></a>

## 8.5 Remarks

<sup>[▶ 1:19:20](https://www.youtube.com/watch?v=qwIoCu7vwLQ&t=4760s)</sup>

**(1) A new formulation of quantum mechanics.** As already said, the path integral gives a new conceptual way to think about quantum mechanics. It is equivalent to the Schrödinger formulation: one can show that the $`K`$ calculated with the path integral satisfies the Schrödinger equation,

<a id="eq-8.45"></a>

```math
i \partial_{t} K = - \frac{1}{2 m} \partial_{x}^{2} K + V ( x ) K . \qquad \text{(8.45)}
```

This guarantees that the wave function obtained by integrating against this $`K`$, as in [(8.13)](#eq-8.13), satisfies the Schrödinger equation too. The proof is again left for [problem set 5](47-problem-set-5.md).

**(2) Classical and quantum mechanics in contrast.** In classical mechanics there is one fixed path, determined by the equation of motion. In quantum mechanics we sum over all possible paths, weighted by the action.

![Figure 8.2](images/notes-lec08-fig2.svg)

_Figure 8.2: The single path of classical mechanics (CM, above) and the sum over all paths of quantum mechanics (QM, below) between_ $`( x' , t' )`$ _and_ $`( x , t )`$ _(board at ▶ 1:21:55)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:21:55](images/notes-lec08-fig2.png)

</details>

Next time we are ready to go to field theory. If one is familiar with everything here, going to field theory is immediate; it is just a change of notation. As we said, a field theory is quantum mechanics with an infinite number of degrees of freedom, and once one understands one degree of freedom, one can generalize to an infinite number of them just by changing the notation. So next time we can immediately write down the path integral for quantum field theory, and then talk about interactions.

---

[← Lecture 7 Notes](10a-lecture-7-notes.md) · [Contents](00-contents.md) · [Lecture 8: transcript](11-lecture-8-path-integral-formalism-for-non-relativistic-quantum-mechanics.md) · [Lecture 9 Notes →](12a-lecture-9-notes.md)

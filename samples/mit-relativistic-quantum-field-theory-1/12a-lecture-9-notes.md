<!-- pdf2md:added -->
[← Lecture 8 Notes](11a-lecture-8-notes.md) · [Contents](00-contents.md) · [Lecture 9: transcript](12-lecture-9-path-integral-formalism-for-qft-computation-of-time-ordered-correlation-functions.md) · [Lecture 10 Notes →](13a-lecture-10-notes.md)

---

# Lecture 9 Notes

<sup>Lecture 9 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=GZQ-8pg7bgk), the text between them is rewritten from the [transcript](12-lecture-9-path-integral-formalism-for-qft-computation-of-time-ordered-correlation-functions.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-9-mar-6-2023"></a>Lecture 9 (Mar. 6, 2023)

_Generalization of the path integral formalism to a quantum field theory, time-ordered correlation functions from path integrals in a quantum mechanical system, a trick for obtaining vacuum correlation functions, generating functional._

<a id="s-9-1"></a>

## 9.1 Recap: The Path Integral Formulation of Quantum Mechanics

<sup>[▶ 0:11](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=11s)</sup>

Last time, we talked about the path integral formulation of quantum mechanics. Let us recall the main idea.

Classically, if we specify the initial location $`( t' , x' )`$ and the final location $`( t , x )`$, there is a unique trajectory between them. Quantum mechanically, one asks a different question: if the particle is at $`x'`$ at time $`t'`$, what is the transition amplitude $`\langle x , t | x' , t' \rangle`$ for it to be at $`x`$ at time $`t`$? The answer is that one sums over all possible paths between $`( t' , x' )`$ and $`( t , x )`$, each path weighted by the exponential of $`i / \hbar`$ times its action:

<a id="eq-9.1"></a>

```math
\langle x , t | x' , t' \rangle = \sum_{\text{paths}} e^{\frac{i}{\hbar} S [ \text{path} ]} = \int_{x ( t' ) = x'}^{x ( t ) = x} Dx ( t ) \; e^{\frac{i}{\hbar} S [ x ( t ) ]} . \qquad \text{(9.1)}
```

For each path one evaluates the action; the $`\hbar`$ is explicit here because the action has the unit of $`\hbar`$. The second expression is the mathematical notation for the sum over paths: one integrates over all trajectories $`x ( t )`$ with the endpoints fixed, $`x ( t' ) = x'`$ and $`x ( t ) = x`$. For a particle in one dimension the action is

<a id="eq-9.2"></a>

```math
S [ x ( t ) ] = \int_{t'}^{t} dt'' \left( \frac{1}{2} m \dot{x}^{2} - V ( x ) \right) . \qquad \text{(9.2)}
```

The integration $`\int Dx ( t )`$ is a shorthand notation for a limit,

<a id="eq-9.3"></a>

```math
\int Dx ( t ) \equiv \lim_{N \to \infty} \left( \frac{m}{2 \pi i \Delta t} \right)^{\frac{N}{2}} \int dx_{1} \cdots dx_{N - 1} \qquad \text{(9.3)}
```

(written with $`\hbar = 1`$, as is everything below). One divides the interval from $`t'`$ to $`t`$ into $`N`$ segments of length $`\Delta t`$; at the intermediate time $`t_{i}`$ the location of the path is $`x_{i}`$, and one integrates over all the $`x_{i}`$.

A simple example is the **free particle**, for which the action is particularly simple,

<a id="eq-9.4"></a>

```math
S = \int \frac{1}{2} m \dot{x}^{2} \, dt . \qquad \text{(9.4)}
```

Since this is quadratic in $`x`$, the path integral is a Gaussian integral. Schematically, when the action is of this form, the path integral can be written in the general form

<a id="eq-9.5"></a>

```math
\int Dx ( t ) \, \exp \left[ \frac{i}{2} \int dt \, dt' \; x ( t ) \, K ( t , t' ) \, x ( t' ) \right] = \frac{C}{\sqrt{\det K}} , \qquad \text{(9.5)}
```

where the kernel $`K ( t , t' )`$ is, in this case, some delta function (it was written down explicitly last time). For a Gaussian integral we can directly write down the answer: a constant $`C`$ divided by the square root of the determinant of $`K`$, where the determinant is defined in the space of functions. This, too, follows from the discrete case by taking the continuum limit.

From the questions:

- The computation can in principle also be done in another basis, for instance in momentum space, and we will talk about how to generalize it. But the formulation in the position basis is the fundamental one, because it is the most intuitive; written in another basis, the path integral is essentially reduced to this one.
- The exponent in [(9.5)](#eq-9.5) has an $`i`$ in front, so how does the integral converge? In the same way as the ordinary Gaussian integral with an $`i`$ in the exponent, [(9.6)](#eq-9.6) below. One needs a small mathematical trick to do that integral, but it is defined: we can give it a value.

<a id="eq-9.6"></a>

```math
\int_{- \infty}^{+ \infty} dx \; e^{i x^{2}} \qquad \text{(9.6)}
```

<a id="s-9-2"></a>

## 9.2 Generalization to Field Theory

<sup>[▶ 9:00](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=540s)</sup>

**9.2.1 The Transition Amplitude**

So far we have the path integral for quantum mechanics with one degree of freedom. It generalizes immediately to more degrees of freedom, and nothing really changes: with three particles, say, one integrates over $`Dx_{1} \, Dx_{2} \, Dx_{3}`$ and uses the action in the same way. A field theory is then obtained by taking the number of degrees of freedom to infinity.

We only need to make replacements in the different places. The dynamical variable of a single particle is the operator $`\hat{x} ( t )`$; its counterpart in field theory is the field variable,

<a id="eq-9.7"></a>

```math
\hat{x} ( t ) \; \longrightarrow \; \hat{\phi} ( t , \vec{x} ) . \qquad \text{(9.7)}
```

The quantity corresponding to the transition amplitude is

<a id="eq-9.8"></a>

```math
\langle x , t | x' , t' \rangle \; \longrightarrow \; \langle \phi ( \vec{x} ) , t | \phi' ( \vec{x} ) , t' \rangle = \langle \phi ( \vec{x} ) | \, e^{- i H ( t - t' )} \, | \phi' ( \vec{x} ) \rangle . \qquad \text{(9.8)}
```

The way to think about this is, again, to view $`\vec{x}`$ as a label: it is as if we had an infinite number of positions. We have an infinite number of $`\phi`$'s, the eigenvalues of the operator $`\hat{\phi}`$ at time $`t`$, and similarly the $`\phi'`$ at time $`t'`$. The state $`| \phi ( \vec{x} ) \rangle`$ is the "position eigenstate" of the field theory. $`H`$ is now the field theory counterpart of the Hamiltonian, for instance

<a id="eq-9.9"></a>

```math
H = \int d^{3} x \, \mathcal{H} , \qquad \mathcal{H} = \frac{1}{2} \pi^{2} + \frac{1}{2} ( \nabla \phi )^{2} + V ( \phi ) , \qquad \text{(9.9)}
```

but its details do not matter.

We can now use the same technique as last time: split the time interval from $`t'`$ to $`t`$ into many infinitesimal pieces, and insert a complete set of states of $`\phi`$ over and over. The only difference is that there is now an infinite number of degrees of freedom. The notation becomes a little more complicated, but if one keeps the correspondence with the single-particle case clearly in mind, everything goes through exactly as before, and we do not repeat the procedure. The result is again a path integral,

<a id="eq-9.10"></a>

```math
\langle \phi ( \vec{x} ) , t | \phi' ( \vec{x} ) , t' \rangle = \int_{\phi ( t' , \vec{x} ) = \phi' ( \vec{x} )}^{\phi ( t , \vec{x} ) = \phi ( \vec{x} )} D\phi ( \vec{x} , t ) \; e^{i S [ \phi ]} , \qquad \text{(9.10)}
```

an integral over all possible configurations of $`\phi`$ with the boundary conditions $`\phi ( t' , \vec{x} ) = \phi' ( \vec{x} )`$ and $`\phi ( t , \vec{x} ) = \phi ( \vec{x} )`$. Here $`S`$ is the action for $`\phi`$: the integral of the Lagrangian over time has become the four-dimensional integral of the Lagrangian density,

<a id="eq-9.11"></a>

```math
S [ \phi ] = \int d^{4} x \; \mathcal{L} ( \phi , \dot{\phi} ) , \qquad \mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - V ( \phi ) , \qquad \text{(9.11)}
```

with some potential $`V ( \phi )`$. This works identically for any scalar field theory.

Whenever you get confused about the path integral in field theory, translate the problem into the language of a single particle by the replacements above. And whenever you get confused about the path integral in quantum mechanics, reduce it to a finite-dimensional integral. Always reduce to the simpler case; often the confusion can be settled there.

**9.2.2 The Meaning of the Measure**

<sup>[▶ 16:05](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=965s)</sup>

In words, [(9.10)](#eq-9.10) says: integrate over all possible configurations of $`\phi`$ between $`t'`$ and $`t`$, with the initial configuration $`\phi' ( \vec{x} )`$ and the final configuration $`\phi ( \vec{x} )`$.

Previously, in the discrete form, $`Dx ( t )`$ corresponded to the product of the $`dx_{i}`$ at all the different times. In the continuum limit this is a product over all values of $`t`$, with an integral over the value of $`x`$ at each particular $`t`$:

<a id="eq-9.12"></a>

```math
Dx ( t ) = \prod_{i} dx_{i} = \prod_{t} dx_{t} , \qquad \text{(9.12)}
```

up to the prefactor in [(9.3)](#eq-9.3). For $`\phi`$ it is the same thing. Now $`\phi ( \vec{x} )`$ is the dynamical variable, and $`\vec{x}`$ is its label: each $`\vec{x}`$ labels one degree of freedom. So one first takes the product over all values of $`\vec{x}`$, which enumerates the degrees of freedom, just as a five-dimensional integral has a product of five integration variables. Each of these variables is a function of $`t`$, and for each of them one uses [(9.12)](#eq-9.12):

<a id="eq-9.13"></a>

```math
D\phi ( \vec{x} , t ) = \prod_{\vec{x}} D\phi_{\vec{x}} ( t ) = \prod_{t , \vec{x}} d\phi_{\vec{x} , t} . \qquad \text{(9.13)}
```

One has a product over all values of $`t`$ and $`\vec{x}`$, and integrates over all possible values of $`\phi`$ at the point $`\vec{x}`$ and time $`t`$. Remember that $`t`$ here always lies between $`t'`$ and $`t`$.

Once you have learned this trick of reduction, you will be able to settle all your confusions about these definitions.

From the questions: the second equality in [(9.12)](#eq-9.12) only rewrites the product in continuum form. In the discrete form there is a $`dx_{i}`$ at each time $`t_{i}`$; in the limit of infinitely many steps there is, essentially, an integration over $`x`$ at each point $`t`$.

**9.2.3 Free and Interacting Theories**

<sup>[▶ 20:25](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=1225s)</sup>

Other than the additional "label" $`\vec{x}`$, the path integral for a scalar field is essentially identical to that in quantum mechanics.

The path integral can be defined in this way for a general $`V ( \phi )`$; it does not matter what $`V`$ is, just as it did not matter in the single-particle case. For the free theory,

<a id="eq-9.14"></a>

```math
V ( \phi ) = \frac{1}{2} m^{2} \phi^{2} , \qquad \text{(9.14)}
```

the action is particularly simple, and the path integral is again Gaussian. The formula [(9.5)](#eq-9.5) applies again, only in a more complicated space: $`K`$ is now an operator on functions not only of $`t`$ but also of $`\vec{x}`$. Once one has generalized to a space of functions, this does not matter; the functions just become more complicated. Conceptually the two cases are the same. We will come back to the free theory in more detail later.

For an interacting theory, quantum field theory essentially reduces to doing the path integral [(9.10)](#eq-9.10): if we know how to do this path integral, we know how to solve the theory.

<a id="s-9-3"></a>

## 9.3 Time-Ordered Correlation Functions in Quantum Mechanics

<sup>[▶ 23:21](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=1401s)</sup>

Let us now think about how to treat the interacting case. Recall that our goal is to compute the vacuum expectation values of time-ordered products of fields,

<a id="eq-9.15"></a>

```math
\langle \Omega | \, T \big( \phi ( x_{1} ) \cdots \phi ( x_{n} ) \big) \, | \Omega \rangle . \qquad \text{(9.15)}
```

We will discuss how to use the path integral to compute this object. Before doing so in field theory, we first understand how to compute the analogous object in quantum mechanics. We will introduce a number of tricks, and all of them carry over to field theory; once we understand the quantum mechanical case, the generalization will again be straightforward.

Consider again the one-particle system with the action [(9.2)](#eq-9.2), and let $`| 0 \rangle`$ be the vacuum (the ground state) of this quantum mechanical system. Since the dynamical variable is now $`x`$, the analog of [(9.15)](#eq-9.15) is

<a id="eq-9.16"></a>

```math
G_{n} = \langle 0 | \, T \big( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) \big) \, | 0 \rangle , \qquad \text{(9.16)}
```

where all the $`\hat{x} ( t_{i} )`$ are operators, at different times. Our goal is to develop techniques to calculate $`G_{n}`$. It turns out that the path integral is the most natural framework in which to think about such time-ordered correlation functions. To see this, we first understand how time ordering arises in a path integral.

**9.3.1 One Operator**

<sup>[▶ 27:22](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=1642s)</sup>

We go back to the transition amplitude between $`( x' , t' )`$ and $`( x , t )`$, and consider some other time $`t_{1}`$ in between, $`t_{1} \in ( t' , t )`$. The simplest case has just one operator: consider $`\langle x , t | \hat{x} ( t_{1} ) | x' , t' \rangle`$.

Most of the tricks in quantum mechanics reduce to one trick, the one we used over and over in deriving the path integral: inserting the identity. If you know how to insert identities at the right place and at the right time, you essentially know all the tricks of quantum mechanics. Here, since the operator is at $`t_{1}`$, we insert the complete set of position eigenstates at $`t_{1}`$, $`\int dx_{1} \, | x_{1} , t_{1} \rangle \langle x_{1} , t_{1} | = 1`$:

<a id="eq-9.17"></a>

```math
\begin{aligned} \langle x , t | \hat{x} ( t_{1} ) | x' , t' \rangle &= \int dx_{1} \, \langle x , t | x_{1} , t_{1} \rangle \langle x_{1} , t_{1} | \hat{x} ( t_{1} ) | x' , t' \rangle \\ &= \int dx_{1} \; x_{1} \, \langle x , t | x_{1} , t_{1} \rangle \langle x_{1} , t_{1} | x' , t' \rangle . \end{aligned} \qquad \text{(9.17)}
```

In the second line we have used that $`\langle x_{1} , t_{1} |`$ is an eigenstate of $`\hat{x} ( t_{1} )`$, so the operator acting on it just gives the eigenvalue $`x_{1}`$.

We know how to compute both of the remaining amplitudes: each of them is a path integral [(9.1)](#eq-9.1). One can plug in these expressions explicitly, but the result is also very intuitive.

![Figure 9.1](images/notes-lec09-fig1.svg)

_Figure 9.1: The paths contributing to $`\langle x , t | \hat{x} ( t_{1} ) | x' , t' \rangle`$. Time runs upward. All paths from $`( t' , x' )`$ to a point $`x_{1}`$ at time $`t_{1}`$ are followed by all paths from there to $`( x , t )`$ (board at ▶ 33:30)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 33:30](images/notes-lec09-fig1.png)

</details>

Previously we summed over all the paths between the two endpoints. Now we first do the path integral from $`( t' , x' )`$ to some location $`x_{1}`$ at time $`t_{1}`$, integrating over all the paths there; we multiply by $`x_{1}`$; then we do the path integral over all the paths from there to $`( x , t )`$; and finally we integrate over $`x_{1}`$. Without the factor $`x_{1}`$ this is trivially equal to the previous path integral: all possible paths up to $`t_{1}`$, all possible paths from $`t_{1}`$ to $`t`$, and an integration over all possible locations at $`t_{1}`$ is the same as an integration over arbitrary paths from the beginning to the end. The only difference is that we now multiply by the value of the path at $`t_{1}`$. So we can immediately write down (in a simplified notation, with the endpoints as the limits of the integral)

<a id="eq-9.18"></a>

```math
\langle x , t | \hat{x} ( t_{1} ) | x' , t' \rangle = \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \, e^{i S [ x ( t ) ]} . \qquad \text{(9.18)}
```

We again integrate over all possible paths between the endpoints, and only multiply the integrand by the value of $`x`$ at the time $`t_{1}`$; this $`x ( t_{1} )`$ is the $`x_{1}`$ of [(9.17)](#eq-9.17). One can get this explicitly by plugging in the formulas and manipulating them, but it is much easier to understand it heuristically from the diagram.

This is very suggestive. It tells us that inserting an operator into the amplitude just means putting the eigenvalue of this operator into the integrand of the path integral.

**9.3.2 Two Operators: Time Ordering**

<sup>[▶ 34:15](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=2055s)</sup>

Now suppose we have two operators. Generalizing [(9.18)](#eq-9.18), one would write

<a id="eq-9.19"></a>

```math
\langle x , t | \hat{x} ( t_{1} ) \hat{x} ( t_{2} ) | x' , t' \rangle = \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \, x ( t_{2} ) \, e^{i S [ x ( t ) ]} \qquad \text{for } t_{1} > t_{2} . \qquad \text{(9.19)}
```

This is correct only for $`t_{1} > t_{2}`$. The paths in the path integral do not come back in time: they only go forward. Here we have to insert two complete sets of states, one at $`t_{1}`$ and one at $`t_{2}`$, and since the path integral cannot come back, the order of the operators on the left-hand side has to be the same as the order in the path integral.

Suppose instead that $`t_{2} > t_{1}`$, with the same expression on the right-hand side. Which operator expression does it correspond to? We just exchange $`\hat{x} ( t_{2} )`$ and $`\hat{x} ( t_{1} )`$:

<a id="eq-9.20"></a>

```math
\langle x , t | \hat{x} ( t_{2} ) \hat{x} ( t_{1} ) | x' , t' \rangle = \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \, x ( t_{2} ) \, e^{i S [ x ( t ) ]} \qquad \text{for } t_{2} > t_{1} . \qquad \text{(9.20)}
```

The path integral always follows the time order, so the operators on the left always have to be time-ordered. The correct formula, which applies for all $`t_{1}`$ and $`t_{2}`$, is therefore

<a id="eq-9.21"></a>

```math
\langle x , t | \, T \big( \hat{x} ( t_{1} ) \hat{x} ( t_{2} ) \big) \, | x' , t' \rangle = \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \, x ( t_{2} ) \, e^{i S [ x ( t ) ]} . \qquad \text{(9.21)}
```

Whatever the values of $`t_{1}`$ and $`t_{2}`$, if we time-order the operators, so that the $`\hat{x}`$ with the larger time always sits in front, the left-hand side is equal to this path integral.

**9.3.3 The Key Formula**

<sup>[▶ 38:36](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=2316s)</sup>

Because time only goes forward in a path integral, **time ordering naturally arises in path integrals**. The result generalizes immediately: for any $`t_{1} , \ldots , t_{n} \in ( t' , t )`$,

<a id="eq-9.22"></a>

```math
\langle x , t | \, T \big( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) \big) \, | x' , t' \rangle = \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \cdots x ( t_{n} ) \, e^{i S [ x ( t ) ]} . \qquad \text{(9.22)}
```

This is the key formula. It is the reason why the path integral is so natural for computing [(9.16)](#eq-9.16): the time ordering comes by itself.

<a id="s-9-4"></a>

## 9.4 Vacuum Correlation Functions

<sup>[▶ 40:55](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=2455s)</sup>

We now have the time ordering. But what we want to compute is the vacuum correlation function, and [(9.22)](#eq-9.22) is a matrix element between position eigenstates. We have to see how to get to the vacuum.

To simplify the notation, we call the whole time-ordered product $`\mathbb{X}`$,

<a id="eq-9.23"></a>

```math
\mathbb{X} \equiv T \big( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) \big) , \qquad G_{n} = \langle 0 | \, \mathbb{X} \, | 0 \rangle , \qquad \text{(9.23)}
```

and we are interested in $`G_{n}`$ for arbitrary $`t_{1} , \ldots , t_{n} \in ( - \infty , + \infty )`$.

**9.4.1 Inserting Position Eigenstates**

Again we insert complete sets of states,

<a id="eq-9.24"></a>

```math
1 = \int dx \, | x , t \rangle \langle x , t | = \int dx' \, | x' , t' \rangle \langle x' , t' | , \qquad \text{with } t \to + \infty , \; t' \to - \infty , \qquad \text{(9.24)}
```

the first on the left of $`\mathbb{X}`$ in [(9.23)](#eq-9.23) and the second on its right. The reason for taking $`t \to + \infty`$ and $`t' \to - \infty`$ is that in [(9.22)](#eq-9.22) the $`t_{i}`$ have to lie between $`t'`$ and $`t`$, and we want to allow arbitrary $`t_{i}`$. Then

<a id="eq-9.25"></a>

```math
\begin{aligned} G_{n} &= \lim_{\substack{t \to + \infty \\ t' \to - \infty}} \int dx \, dx' \; \langle 0 | x , t \rangle \, \langle x , t | \, \mathbb{X} \, | x' , t' \rangle \, \langle x' , t' | 0 \rangle \\ &= \lim_{\substack{t \to + \infty \\ t' \to - \infty}} \int dx \, dx' \; \psi_{0}^{*} ( x ) \, \psi_{0} ( x' ) \int_{( x' , t' )}^{( x , t )} Dx ( t ) \; x ( t_{1} ) \cdots x ( t_{n} ) \, e^{i S [ x ( t ) ]} . \end{aligned} \qquad \text{(9.25)}
```

The middle factor is the path integral [(9.22)](#eq-9.22), which we already know. The other two factors are simple: they are essentially the vacuum wave function,

<a id="eq-9.26"></a>

```math
\langle x' , t' | 0 \rangle = \psi_{0} ( x' ) , \qquad \text{(9.26)}
```

the wave function of the ground state.

> [!NOTE]
> **Note by Claude.** [(9.25)](#eq-9.25) and [(9.26)](#eq-9.26) are as on the board (which abbreviates the path integral in the second line of [(9.25)](#eq-9.25) by a star referring to [(9.22)](#eq-9.22)). They take the ground state to be time independent, as the lecture says in answer to a question below. With the ground state energy $`E_{0}`$ kept, $`| x' , t' \rangle = e^{i H t'} | x' \rangle`$ gives $`\langle x' , t' | 0 \rangle = e^{- i E_{0} t'} \psi_{0} ( x' )`$ and $`\langle 0 | x , t \rangle = e^{i E_{0} t} \psi_{0}^{*} ( x )`$, so the second line of [(9.25)](#eq-9.25) carries the additional phase $`e^{i E_{0} ( t - t' )}`$. It is equal to $`1`$ if energies are measured from the ground state, and it cancels the factor $`e^{- i E_{0} ( t - t' )}`$ that the matrix element itself carries, as [(9.34)](#eq-9.34) shows.

**This trick applies to any state**, not only to the vacuum: the correlation function in any state can be reduced to the path integral by inserting [(9.24)](#eq-9.24). One just gets two more integrals to do: one takes the path integral and integrates it against the initial and the final wave functions.

From the questions:

- $`| 0 \rangle`$ here is the ground state, the energy eigenstate of lowest energy. One can take other states too; there will then just be some other wave function in [(9.25)](#eq-9.25).
- For other states, the wave functions in [(9.25)](#eq-9.25) in general depend on $`t`$ and $`t'`$, and one has to take the limit in the wave functions as well. Here we are using the simplification that the ground state is time independent.

**9.4.2 Another Trick for the Vacuum**

<sup>[▶ 49:48](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=2988s)</sup>

For the vacuum there is another trick, which makes the two additional integrals $`\int dx \, dx'`$ unnecessary.

This trick is very important, also in quantum field theory. For a harmonic oscillator we know the ground state wave function. But for an anharmonic oscillator, for which we do not know how to solve for the ground state wave function, [(9.25)](#eq-9.25) would be a nightmare. And in quantum field theory, in particular in the interacting case, we do not know the wave function. So although [(9.25)](#eq-9.25) formally gives the answer, in practice it is often not convenient to use. Fortunately, for the ground state there is an additional trick with which we do not need the ground state wave function at all. It is specific to the vacuum, and cannot be applied to other states.

Forget [(9.25)](#eq-9.25), and go back to the matrix element of [(9.22)](#eq-9.22). Consider

<a id="eq-9.27"></a>

```math
\lim_{\substack{t \to + \infty \\ t' \to - \infty}} \langle x , t | \, \mathbb{X} \, | x' , t' \rangle = \sum_{n , m} \langle x , t | m \rangle \, \langle m | \, \mathbb{X} \, | n \rangle \, \langle n | x' , t' \rangle . \qquad \text{(9.27)}
```

We have again inserted the identity on both sides of $`\mathbb{X}`$, but now in a different way: expressed through the complete set of energy eigenstates, $`1 = \sum_{m} | m \rangle \langle m |`$, which we label formally by $`m`$ and $`n`$. (This $`n`$ labels energy eigenstates; it is not the number of operators in $`G_{n}`$.) The limit is to be kept in mind in what follows; we do not copy it every time.

In this sum, the term with $`n = 0`$ and $`m = 0`$ contains $`\langle 0 | \mathbb{X} | 0 \rangle`$, the object we want. But the sum also contains many other terms. We now use a trick to isolate the piece with $`n = 0`$ and $`m = 0`$. This is a commonly used technique, not only in quantum field theory but in many areas of physics.

**9.4.3 Selecting the Ground State**

<sup>[▶ 54:17](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=3257s)</sup>

To explain the trick, look at the last factor of [(9.27)](#eq-9.27). The state $`| x' , t' \rangle`$ is written in the Heisenberg picture; we translate it into the more familiar Schrödinger picture, and then use that $`\langle n |`$ is an energy eigenstate:

<a id="eq-9.28"></a>

```math
\lim_{t' \to - \infty} \langle n | x' , t' \rangle = \lim_{t' \to - \infty} \langle n | \, e^{i H t'} \, | x' \rangle = \lim_{t' \to - \infty} e^{i E_{n} t'} \, \langle n | x' \rangle . \qquad \text{(9.28)}
```

We select the ground state in the following way. Imagine giving $`E_{n}`$ a small imaginary part,

<a id="eq-9.29"></a>

```math
E_{n} \to E_{n} ( 1 - i \epsilon ) \qquad \big( \text{or } H \to H ( 1 - i \epsilon ) \big) , \qquad \epsilon > 0 , \qquad \text{(9.29)}
```

where $`\epsilon`$ is a small positive number; equivalently, the Hamiltonian is given a slightly imaginary part. Then

<a id="eq-9.30"></a>

```math
\lim_{t' \to - \infty} \langle n | x' , t' \rangle = \lim_{t' \to - \infty} e^{i E_{n} ( 1 - i \epsilon ) t'} \, \langle n | x' \rangle , \qquad \text{(9.30)}
```

and the effect of the $`\epsilon`$ is the real factor

<a id="eq-9.31"></a>

```math
e^{\epsilon E_{n} t'} , \qquad E_{n} > E_{0} \quad \text{for } n > 0 . \qquad \text{(9.31)}
```

By definition $`E_{n} > E_{0}`$ for $`n > 0`$. Now $`t'`$ goes to $`- \infty`$ and $`\epsilon`$ is positive, so for any state that is not the ground state this factor is exponentially small compared with that of the ground state: since $`E_{n} - E_{0} > 0`$, the ratio between the factor of any excited state and the factor of the ground state goes to zero. Taking out the overall factor that belongs to the ground state, all the other coefficients go to zero, and we get

<a id="eq-9.32"></a>

```math
\lim_{t' \to - \infty} \langle n | x' , t' \rangle = \begin{cases} e^{i E_{0} ( 1 - i \epsilon ) t'} \, \langle 0 | x' \rangle & n = 0 \\ 0 & n \neq 0 . \end{cases} \qquad \text{(9.32)}
```

So in one shot this selects $`n = 0`$. With the same sign of $`\epsilon`$ it also selects $`m = 0`$, as one easily checks for $`t \to + \infty`$:

<a id="eq-9.33"></a>

```math
\lim_{t \to + \infty} \langle x , t | m \rangle = \lim_{t \to + \infty} e^{- i E_{m} ( 1 - i \epsilon ) t} \, \langle x | m \rangle = \begin{cases} e^{- i E_{0} ( 1 - i \epsilon ) t} \, \langle x | 0 \rangle & m = 0 \\ 0 & m \neq 0 . \end{cases} \qquad \text{(9.33)}
```

This simple trick beautifully selects the piece with $`m = 0`$ and $`n = 0`$. The remaining overlaps $`\langle 0 | x' \rangle = \psi_{0}^{*} ( x' )`$ and $`\langle x | 0 \rangle = \psi_{0} ( x )`$ are just the ground state wave function, and [(9.27)](#eq-9.27) becomes

<a id="eq-9.34"></a>

```math
\lim_{\substack{t' \to - \infty \\ t \to + \infty}} \langle x , t | \, \mathbb{X} \, | x' , t' \rangle = \psi_{0}^{*} ( x' ) \, \psi_{0} ( x ) \, \langle 0 | \, \mathbb{X} \, | 0 \rangle \times e^{- i E_{0} ( 1 - i \epsilon ) ( t - t' )} . \qquad \text{(9.34)}
```

Everything else goes to zero.

**9.4.4 The Vacuum Correlation Function as a Ratio**

<sup>[▶ 1:04:45](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=3885s)</sup>

In [(9.34)](#eq-9.34) we have what we want, $`\langle 0 | \mathbb{X} | 0 \rangle`$, but still multiplied by a lot of annoying factors. They are easily got rid of. In the discussion above it did not matter what $`\mathbb{X}`$ is; it can be anything. So we can take $`\mathbb{X} = 1`$, and similarly, for exactly the same reason,

<a id="eq-9.35"></a>

```math
\lim_{\substack{t \to + \infty \\ t' \to - \infty}} \langle x , t | x' , t' \rangle = \psi_{0} ( x ) \, \psi_{0}^{*} ( x' ) \, \langle 0 | 0 \rangle \times e^{- i E_{0} ( 1 - i \epsilon ) ( t - t' )} , \qquad \langle 0 | 0 \rangle = 1 , \qquad \text{(9.35)}
```

with the same factors. $`G_{n}`$ can therefore be written as the ratio of the two:

<a id="eq-9.36"></a>

```math
G_{n} = \lim_{\substack{t \to + \infty \\ t' \to - \infty}} \frac{\langle x , t | \, \mathbb{X} \, | x' , t' \rangle}{\langle x , t | x' , t' \rangle} . \qquad \text{(9.36)}
```

This is the expression for calculating the correlation function, where $`\mathbb{X}`$ is any time-ordered product. For each of the two matrix elements we know the path integral, [(9.22)](#eq-9.22) and [(9.1)](#eq-9.1). So $`G_{n}`$, which is in principle a physical observable, involves the ratio of two path integrals: one with the desired product of $`x`$'s inserted, and one without any insertion. As mentioned before, the evaluation of a path integral produces constants like the $`C`$ and the determinant in [(9.5)](#eq-9.5); such factors cancel between upstairs and downstairs, as we will see explicitly later.

This is a beautiful formula. All the extra factors cancel, and we do not need to know the ground state wave function: we just perform the path integrals. In principle one can take arbitrary $`x`$ and $`x'`$ in [(9.36)](#eq-9.36); it does not matter. Conventionally, just for simplicity, we take

<a id="eq-9.37"></a>

```math
x = x' = 0 . \qquad \text{(9.37)}
```

From the questions:

- To show formally that all the energy levels other than the ground state are suppressed, take out the overall factor that corresponds to the ground state; all the other coefficients then go to zero.
- Why are we allowed to add a small imaginary part to the energy? It is a pure mathematical trick. At the end of the day we let $`\epsilon`$ go to zero, and then we are back at the original Hamiltonian. We have a path integral, and we can design the rule we want, as long as at the end of the day we get the desired quantity. Done in the proper order, the trick just naturally selects the ground state. But the order of the limits is very important; one has to be very careful.
- Whenever we write this $`\epsilon`$ we assume $`\epsilon > 0`$.
- One cannot get around this with a stationary phase or saddle point argument. The other contributions must not merely be suppressed: they have to go to zero, genuinely.
- Why can both endpoints $`x`$ and $`x'`$ be chosen freely? They only come into the prefactors $`\psi_{0} ( x ) \, \psi_{0}^{*} ( x' )`$ of [(9.34)](#eq-9.34) and [(9.35)](#eq-9.35), which cancel between the two. The path integrals are limited only by $`t'`$ and $`t`$; the specific value of each path integral does depend on $`x`$ and $`x'`$, but the dependence cancels between upstairs and downstairs. One also sees this from the formula itself: the left-hand side of [(9.36)](#eq-9.36) does not depend on $`x`$ and $`x'`$, so the right-hand side must not either, or the formula would be wrong at once.
- When is $`\epsilon`$ taken to zero? We normally leave this implicit. One keeps a small $`\epsilon`$ while doing the path integral, takes the limits $`t \to + \infty`$, $`t' \to - \infty`$ first (they are part of the calculation), and only after everything has been calculated sets $`\epsilon`$ to zero. This guarantees that the vacuum has been selected. The final answer does not depend on $`t`$ and $`t'`$ either, because this is a correlation function in the vacuum.

<a id="s-9-5"></a>

## 9.5 Generating Functions

<sup>[▶ 1:12:30](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=4350s)</sup>

There is one more trick. We now know how to calculate $`G_{n}`$ for an arbitrary $`\mathbb{X}`$. But it is often not the smartest way to calculate such an $`n`$-point function directly. There is something a little more clever, called the generating functional.

**9.5.1 An Ordinary Integral**

Let us go back to an ordinary integral. Suppose we want to do an integral like

<a id="eq-9.38"></a>

```math
Z_{n} = \int dx \; e^{i \lambda f ( x )} \, x^{n} , \qquad \text{(9.38)}
```

with some phase, as in the path integral, and with $`x`$ raised to the power $`n`$, some integer; this is the parallel of the $`n`$-point function. One can just calculate this integral for each $`n`$. But often there is a better way. Instead of calculating it for the individual $`n`$, consider the quantity

<a id="eq-9.39"></a>

```math
Z ( a ) = \int dx \; e^{i \lambda f ( x ) + i a x} . \qquad \text{(9.39)}
```

We are interested in this object because, if we expand the exponential factor in a power series in $`a`$, the $`n`$-th term gives $`x^{n}`$:

<a id="eq-9.40"></a>

```math
Z ( a ) = \sum_{n = 0}^{\infty} \frac{( i a )^{n}}{n !} \, Z_{n} . \qquad \text{(9.40)}
```

So $`Z_{n}`$ is the $`n`$-th coefficient of the power series of $`Z ( a )`$. If we compute $`Z ( a )`$ in one shot, every $`Z_{n}`$ follows from its Taylor series. This is also written as

<a id="eq-9.41"></a>

```math
Z_{n} = \frac{1}{i^{n}} \left. \frac{\partial^{n} Z ( a )}{\partial a^{n}} \right|_{a = 0} . \qquad \text{(9.41)}
```

Taking $`n`$ derivatives with respect to $`a`$ gets rid of the lower powers, and setting $`a = 0`$ gets rid of the higher powers, so that only the term with $`Z_{n}`$ is picked out. $`Z ( a )`$ is called the **generating function**.

**9.5.2 The Generating Functional**

<sup>[▶ 1:17:10](https://www.youtube.com/watch?v=GZQ-8pg7bgk&t=4630s)</sup>

One final remark. We want to compute $`G_{n} = \langle 0 | T ( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) ) | 0 \rangle`$. Looking only at the upstairs of [(9.36)](#eq-9.36), this is the path integral

<a id="eq-9.42"></a>

```math
\int Dx ( t ) \; \mathbb{X} \, e^{i S [ x ( t ) ]} , \qquad \text{(9.42)}
```

where $`\mathbb{X}`$ now stands for the product $`x ( t_{1} ) \cdots x ( t_{n} )`$. Again, instead of computing each of these separately, we can use the idea of a generating function and consider

<a id="eq-9.43"></a>

```math
Z [ J ( t ) ] = \int Dx ( t ) \; e^{i S [ x ( t ) ] + i \int_{- \infty}^{+ \infty} dt \, J ( t ) \, x ( t )} . \qquad \text{(9.43)}
```

It is the same story: if we expand the second factor, the term of $`n`$-th power generates [(9.42)](#eq-9.42) as a coefficient. We will discuss this in more detail next time. Often, instead of computing $`G_{n}`$ directly, we compute such a **generating functional**, which makes things much easier.

> [!NOTE]
> **Note by Claude.** On the board [(9.42)](#eq-9.42) is written as an equation, $`G_{n} = \langle 0 | T ( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) ) | 0 \rangle = \int Dx ( t ) \, \mathbb{X} \, e^{i S [ x ( t ) ]}`$, while the lecturer says that he is looking only at the upstairs. By [(9.36)](#eq-9.36), $`G_{n}`$ is this path integral divided by the same path integral without $`\mathbb{X}`$.

With this preparation we are ready to tackle how such objects are actually found in quantum mechanics. Once we have that, doing field theory will be automatic, and we will then know how to calculate scattering amplitudes.

---

[← Lecture 8 Notes](11a-lecture-8-notes.md) · [Contents](00-contents.md) · [Lecture 9: transcript](12-lecture-9-path-integral-formalism-for-qft-computation-of-time-ordered-correlation-functions.md) · [Lecture 10 Notes →](13a-lecture-10-notes.md)
